//! The Energy grenade's bolts (#74): "Releases a maelstrom of charged electrical bolts upon
//! detonation."
//!
//! Its blast is play_grenade.rs's like any other (fuse 1.75 s from landing; the explosion
//! h_f7d6b42e: Damage 39-97.5, damage-type 6 = DTYPE_PARTICLE in the XBE's table at 0x3bd9d0,
//! radius 9; the effect type h_e1f6c1e6: stun_grenade_master + stun_hit_s, sound f875b6c6, no
//! light; decal h_f4d65518), but its damage isn't dealt at once: bolts carry it.
//!
//! What the data and the recording (todo/Energy Grenade.mp4; the reference agent's frames)
//! give:
//!  - stun_grenade_master's emitter throws ~6-7 particles in its first 0.33 s (24/s to 0.22 s,
//!    then down to 0 at 0.33 s), at 3.84 m/s, each carrying the effect "stun_grenade" (its
//!    effect appearance, ale_fx.rs CLASS_SPAWNER): a beam ribbon (ARCb, blue-white, 0.59 m wide)
//!    through ~26 particles laid over 0.3 s by an emitter whose offset sweeps 5.8 m out along
//!    its z in 0.2 s while jittering sideways and climbing, each drifting 1.6 m/s for 0.49 s.
//!    That's a bolt: a jagged strand reaching out ~6 m from a head crawling out at 3.84 m/s,
//!    gone 0.8 s after it starts. The recording: 3-8 strands, crawling out from +0.1-0.18 s to
//!    +0.77-0.83 s; 3.84 m/s for 0.8 s plus the 5.8 m reach is ~9 m, the explosion's radius.
//!  - The bolts strike bodies in reach, living and dead: strands end on a standing squadmate
//!    and on corpses; a corpse is thrown into the air; Hawk at the grenade died at +0.13 s;
//!    Brutus (the thrower, at 0 m) lost 31.5% of his bar in one step at +0.2 s; a squadmate
//!    further off was thrown up and back at +0.6 s, down ~1 s, then up again, not killed. (That
//!    recording is gone from `todo/`, and the code has no push for a living character: a blast
//!    never moves one, so what the squadmate did was a clip, the AI's dive or a dodge; the demo
//!    gives a living body the damage and nothing else, #471.)
//!
//! Whether the game's bolts seek bodies, or are random bolts drawn to bodies near them, the
//! recording doesn't settle. Here (an inference): the master effect's own random bolts run as
//! the data has them, and every body within the radius draws a bolt of its own (`Bolt`) from
//! the middle toward it, which strikes it when its reach gets there; the damage comes with the
//! strike, and a kill's shoves on the body.

use super::*;
use bf_viewer::bf::hash::h;

/// The ALE effect whose bolts the blast releases (in the explosion's effect type's list): a blast
/// with it deals its damage through bolts (`releases_bolts`).
const BOLT_MASTER: &str = "stun_grenade_master";
/// The bolts' first strike, after the blast (s): Hawk, at the grenade, died at +0.13 s in the
/// recording; Brutus at 0 m lost his 31.5% at +0.2 s (the health bar may lag a frame or two).
/// Measured.
const BOLT_DELAY: f32 = 0.13;
/// How fast a bolt's head crawls out (m/s): stun_grenade_master.emt's particle SPEED, 3.84.
const BOLT_SPEED: f32 = 3.84;
/// How far a bolt reaches out from its head (m) and in how long (s): stun_grenade.emt's offset
/// along z, 5.80 m at 0.198 s.
const BOLT_REACH: f32 = 5.8;
const BOLT_REACH_TIME: f32 = 0.198;
/// The least a bolt's reach is scaled to, for a body at the grenade (the thrower standing on it):
/// a short arc on them, not a dot. The demo's choice.
const BOLT_MIN_SCALE: f32 = 0.15;
/// How long a bolt's entity stays (s): its emitter's 0.32 s plus its particles' 0.49 s
/// (stun_grenade.emt LIFESPAN and LIFE), and some.
const BOLT_LIFE: f32 = 0.9;
/// The thrower's damage from a bolt, as a share of the explosion's Damage max: Brutus at 0 m lost
/// 31.5% of his 105 HP (33) in one step, 0.34 of 97.5. Fitted to that one measurement; the game's
/// rule isn't in yet (#112; the Frag's thrower took 0.2 x the roll, play_grenade.rs SELF_DAMAGE:
/// 7.8-19.5 here, which the recording's 33 doesn't fit). Measured on the campaign's Brutus, so it
/// holds STANDARD's step for the squad already (divided out before the step, play_damage.rs).
const SELF_BOLT: f32 = 0.34;
/// The push the strike hands `hurt` (m/s, world: back and up), which becomes the death push a
/// dying character's dropped gun takes (play.rs `death_push`). The amounts are the demo's (the
/// data has none). Nothing living is moved by it (#471), and a corpse is shoved by the damage
/// handler's request (#366).
const THROW_BACK: f32 = 3.0;
const THROW_UP: f32 = 4.0;
/// The push a blast's hit record carries when its weapon type's is 0: 2 (FUN_0022c4d0 at
/// 0x22c878-0x22c89d, `play_grenade.rs`' blast kills do the same). The Energy's own is 2
/// (`<bullet h_e39b994b="2">`, #366's take03 / take05: push 2.0), so this is the same.
const BLAST_DEFAULT_PUSH: f32 = 2.0;

/// Blasts that release bolts this frame: (grenade type, where, the thrower's character), from
/// play_grenade.rs's `fly_grenades`.
#[derive(Resource, Default)]
pub struct BoltRequests(pub Vec<(usize, Vec3, usize)>);

/// A bolt drawn to a body: from `from` (the blast, on the ground) toward the body at `dist` m
/// along `dir` (flat), its head crawling out at BOLT_SPEED and stopping where its reach (scaled
/// to `scale` x BOLT_REACH) ends on the body.
pub(super) struct Bolt {
    kind: usize,
    thrower: usize,
    /// the struck body (`Player::who`)
    target: Who,
    from: Vec3,
    dir: Vec3,
    dist: f32,
    scale: f32,
    /// seconds since the blast
    age: f32,
    /// the bolt's effect (stun_grenade), once it has started
    entity: Option<Entity>,
    struck: bool,
    /// sim time of the blast (for BF_GRENADE_LOG)
    blast_time: f32,
}

/// The bolts out.
#[derive(Resource, Default)]
pub(super) struct Bolts(Vec<Bolt>);

/// The bolt requests and the bolts out, emptied when a map starts.
pub fn plugin(app: &mut App) {
    app.init_resource::<BoltRequests>().init_resource::<Bolts>()
        .add_systems(OnEnter(AppState::Playing), clear);
    // (`strike` runs in play_grenade.rs's chain, right after the blasts that request bolts)
}

/// A squad deathmatch's next round (#800, play_match.rs `restart_world`): an Energy blast's bolts
/// still crawling to their bodies stop, their effects gone with them (the world's blast pool,
/// world+0x1fc, emptied: FUN_00088cf0 erases its entries with the list erase FUN_00089f40). How
/// many bolts it stopped, those asked for included (the log's).
pub(super) fn round_sweep(world: &mut World) -> usize {
    let asked = world.resource_mut::<BoltRequests>().0.drain(..).count();
    let bolts: Vec<Option<Entity>> = world.resource_mut::<Bolts>().0.drain(..).map(|b| b.entity).collect();
    for &e in bolts.iter().flatten() {
        let _ = world.try_despawn(e);
    }
    asked + bolts.len()
}

/// A new map: no bolts.
fn clear(mut requests: ResMut<BoltRequests>, mut bolts: ResMut<Bolts>) {
    requests.0.clear();
    bolts.0.clear();
}

/// Whether a grenade type's blast deals its damage through bolts (its effect type has
/// BOLT_MASTER: the Energy).
pub fn releases_bolts(kit: &super::grenade::GrenadeKit) -> bool {
    kit.blast_fx.effects.contains(&h(BOLT_MASTER))
}

/// Where a character's body is (world): where the ragdoll lies, for the dead; else where they
/// stand.
fn body_place(u: &Player) -> Vec3 {
    if u.dead { u.body_at.unwrap_or(u.position) } else { u.position }
}

/// New blasts draw a bolt to every body in their radius; bolts crawl out, and strike: the
/// damage (the thrower SELF_BOLT of Damage max, the others Damage max falling to nothing at the
/// radius, as play_grenade.rs's blasts; both times the character's factor for damage-type 6,
/// play_damage.rs `vulnerability`: Flint's x2), the red tint for the player, the damage handler's
/// shove for a corpse (`grenade::blast_on_corpse`, #366) and the
/// death's own shoves for a kill (`ragdoll::death_shoves`, a Frag's: type 6, push 2).
#[allow(clippy::too_many_arguments)]
pub(super) fn strike(mut commands: Commands, time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut game: ResMut<GameData>,
          kits: Option<Res<super::grenade::GrenadeKits>>, mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
          (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
          mut requests: ResMut<BoltRequests>, mut bolts: ResMut<Bolts>, mut tint: ResMut<super::grenade::ScreenTint>,
          mut places: Query<&mut Transform>, test: Option<Res<super::testmap::TestMap>>, difficulty: Res<super::damage::Difficulty>) {
    let Some(kits) = kits else { return };
    let dt = frame_dt(&time);
    let log = std::env::var("BF_GRENADE_LOG").is_ok();
    // a bolt to every body (living or dead) in reach of each new blast
    for (kind, at, thrower) in requests.0.drain(..) {
        let Some(kit) = kits.0.get(kind) else { continue };
        let radius = kit.blast.blast_radius;
        // (not to the map editor's stand-in: it has no body, play_editor.rs)
        for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.stand_in) {
            let p = body_place(u);
            let flat = Vec3::new(p.x - at.x, 0.0, p.z - at.z);
            let dist = flat.length();
            if dist >= radius {
                continue;
            }
            let dir = flat.normalize_or(Vec3::Z);
            bolts.0.push(Bolt { kind, thrower, target: u.who(), from: at, dir, dist, scale: (dist / BOLT_REACH).clamp(BOLT_MIN_SCALE, 1.0),
                                age: 0.0, entity: None, struck: false, blast_time: player.sim_time });
            if log {
                println!("t {:.2}: {} bolt to {} ({}) {dist:.1} m away", player.sim_time, kit.def.label, unit_name(u),
                         if u.dead { "dead" } else { "alive" });
            }
        }
    }
    let bolt_fx = ale.as_deref_mut().and_then(|a| a.load_recorded(&mut game.0, &mut images, &mut materials, h(BOLT_MASTER)))
        .and_then(|m| m.children().into_iter().next());
    let instant = test.as_ref().is_some_and(|t| t.instant_kill);
    let p = &mut *player;
    for b in &mut bolts.0 {
        b.age += dt;
        let t = b.age - BOLT_DELAY;
        if t < 0.0 {
            continue;
        }
        // the head crawls out until the reach ends on the body
        let reach = BOLT_REACH * b.scale;
        let head = (BOLT_SPEED * t).min((b.dist - reach).max(0.0));
        let place = Transform::from_translation(b.from + b.dir * head)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, b.dir)).with_scale(Vec3::new(1.0, 1.0, b.scale));
        match b.entity {
            None => if let Some(fx) = &bolt_fx {
                let seed = (b.from.x * 311.0 + b.from.z * 97.0) as u32 ^ b.target.seed().wrapping_mul(0x85EB_CA6B);
                b.entity = Some(commands.spawn((place, Visibility::default(), bf_viewer::ale_fx::AleEffect::once(fx.clone(), 0.0, seed),
                                                AleExpire(BOLT_LIFE), Name::new("energy bolt"))).id());
            },
            Some(e) => if let Ok(mut tr) = places.get_mut(e) {
                *tr = place;
            },
        }
        // it strikes when its reach gets to the body's side (BODY_RADIUS short of the middle):
        // at once for one standing on the grenade
        if b.struck || head + reach * (t / BOLT_REACH_TIME).min(1.0) < b.dist - BODY_RADIUS {
            continue;
        }
        b.struck = true;
        let Some(kit) = kits.0.get(b.kind) else { continue };
        let (radius, max) = (kit.blast.blast_radius, kit.blast.damage);
        let Some((u, leader)) = unit_mut(p, &mut squad, b.target) else { continue };
        let throw = b.dir * THROW_BACK + Vec3::Y * THROW_UP;
        if log {
            println!("t {:.2}: {} bolt strikes {} {:.2} s after the blast, {:.1} m out", p_time(b), kit.def.label, unit_name(u), b.age, b.dist);
        }
        if u.dead {
            // a corpse: the blast's request of the damage handler, as the Frag's (#366's take06:
            // type 6, factor 0, the root body, 58.3 at 3.9 m): no all-body share, so the root is
            // lifted along the blast's way at ~3 m/s and the limbs follow; with the explosion's
            // own push of the root (`ragdoll::blast_corpse`)
            super::grenade::blast_on_corpse(u, &game.0, kit, b.from, b.thrower, &difficulty);
            if log {
                // (all the log can say is whether there is a ragdoll to ask: a vaporised body, or one
                // whose ragdoll isn't built, has none, and `blast_corpse` asks nothing of it)
                println!("  {}'s body {}", unit_name(u), if u.ragdoll.is_some() { "has a ragdoll (the blast's request goes to it)" } else { "has no ragdoll" });
            }
            continue;
        }
        let k = 1.0 - b.dist / radius;
        // (times the character's step and factor for the explosion's damage-type, 6: Flint's
        // x2, play_damage.rs; the thrower's share holds STANDARD's step already, divided out)
        let mut hit = if u.who() == Who::Squad(b.thrower) {
            super::damage::Hit::new(SELF_BOLT * max / super::damage::footage_squad_step(&game.0), "the thrower's share", kit.blast.damage_type)
        } else {
            super::damage::Hit::new(max * k, "Damage max x (1 - d / r)", kit.blast.damage_type)
        }.source(Who::Squad(b.thrower)).from_slot(b.thrower < OTHER);
        let damage = hit.land(u, &game.0, &difficulty, p_time(b));
        let damage = if instant && !leader && u.who() != Who::Squad(b.thrower) { enemies::lethal(u).max(damage) } else { damage };
        // (the thrower stays up, as Brutus did in the recording, and so does everyone else alive: the game
        // pushes no living character with a blast. The bolt names its thrower, a squad member, as the attacker,
        // which is what a squadmate's EVT_DAMAGED_BY_PC is made of, play_squad_hit.rs; one thrown by no squad
        // member, OTHER, names no one)
        hurt(u, &game.0, damage, chatter::Cause::hit(&hit), throw, body_place(u) + Vec3::Y, -1);
        // a kill by it is an ordinary blast kill (#366's take03 / take05: type 6, push 2, a bone
        // body named, the way from the blast's centre to the root, two requests, mean 15.1-15.4
        // m/s, as a Frag's): the Frag's stand-in, the root body struck at the root's place
        // (`grenade::hurt_by_blast`: the game's is the bone body the blast's ball met)
        if u.dead {
            let root = super::missile::root_point(u);
            let push = if kit.blast.push > 0.0 { kit.blast.push } else { BLAST_DEFAULT_PUSH };
            ragdoll::death_shoves(u, ragdoll::Target::Root, root, (root - b.from).normalize_or(Vec3::Y), damage, kit.blast.damage_type, push);
        }
        // (the red tint is for a hit that took something: not the driver parked in a hummer, #649)
        if leader && !super::vehicles::safe_inside(u) {
            tint.0 = 0.0;
        }
        if std::env::var("BF_COMBAT_LOG").is_ok() {
            println!("{} bolt at {:.1} m: {} takes {damage:.1} -> {:.1} / {:.0}", kit.def.label, b.dist, unit_name(u), u.health, u.max_health);
        }
    }
    bolts.0.retain(|b| b.age < BOLT_DELAY + BOLT_LIFE + b.dist / BOLT_SPEED);
}

/// The sim time a bolt's strike happens at (its blast's time + its age), for the log.
fn p_time(b: &Bolt) -> f32 {
    b.blast_time + b.age
}
