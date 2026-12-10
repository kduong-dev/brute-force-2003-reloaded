//! Turrets 7 (#543): the instant-ray turrets' fire. m03_b's two turrets (type h_fb6e2a46, `rate-of-fire`
//! 10) carry a weapon of bullet-type 4, the name table's S_BEAM_EFFECT (0x3bd63c): its Damage 25..20
//! BALLISTIC, bullet range 100, flight effect h_142fd447, hit effect h_f23a93ad, tracer gap h_eeb9e75a 0,
//! falloff mode 0, muzzle effect h_04888600 (ALE h_16448638 and light h_08b5bbab, sound h_f06a5d1b). The
//! other turret weapons in the data (e05's, e16's, m08_b's, m09's and m14's) are bolts, type 0
//! (play_bolts.rs). Sources: FUN_0022f1d0, FUN_002317e0, FUN_00230860, FUN_00230040, FUN_002318e0,
//! FUN_002312e0 and FUN_0022f2a0 in default.xbe (the code map's rows), and the data
//! (decompiled/xml/m03_b/objecttypes-m03_b.xml's `<turret>` block); **no take films these turrets**, so
//! none of this is measured, all of it is read from the code. viewer/docs/play/turrets.md has the checks.
//!
//!  - **Which bullet types are rays** (FUN_0022f1d0, the fire loop's switch on the bullet type, which
//!    FUN_0022f2a0 loads from the weapon data's +0x40 at 0x22f39d-0x22f3a8): 0 and 3 call the bolt's
//!    launch (FUN_0022bac0), 2 the mesh projectile's (FUN_0022fb50), **4 the instant ray's
//!    (FUN_002317e0)**, 5 FUN_0022f9b0 (a trigger-only shot); 1, the name table's RAY_DO_NOT_USE, has no
//!    case and makes nothing: the fire loop (FUN_0022f2a0) then sets only the cooldown, no muzzle effect,
//!    no sound, no muzzle move. So only type 4 is an instant ray, and no turret has a weapon of type 1
//!    (#543's "types 1 and 4" was the name table's, not the dispatch's). Types 2 and 5 have their cases
//!    in the game too, but no turret's weapon has either and the demo's turret code makes no shot of them.
//!  - **The shot** (FUN_002317e0): the ray starts at the weapon's muzzle (+0x22c + 12 k: the point
//!    FUN_0022e4c0 keeps on the barrel's muzzle hardpoint) along the muzzle's aim (+0x25c + 12 k: the
//!    barrel's way, or the aim point FUN_0022e5b0 turns it to, then the accuracy's turn) for the bullet's
//!    range in the holder's hands (FUN_002324c0: the data's 100 with no holder, as a turret's weapon
//!    has). It calls FUN_00230860 with a hit budget of one (the bullet has no pass flag: FUN_00230860's
//!    n = 1, a single hit, not play_rays.rs's multi-hit ray), which casts the world query (FUN_00230040:
//!    FUN_000ddd10, the weapons' filter, mask 0xfffffff8: the bodies of PID 0, 1 and 2, the shooter's
//!    own body left out, the level's blockers not met) and **deals the hit as it is found**, in the
//!    frame of the shot: FUN_002318e0 gives a loose object its push and calls the damage handler
//!    0x22d0b0, with the roll drawn at the hit (FUN_0022c4d0 -> FUN_0022c940: the Damage min..max from
//!    the game's random state; no holder, so no skill's or power-up's factor), times the falloff over
//!    the range (FUN_00223780: the Damage's mode, 0 for this weapon: full damage at any distance), times
//!    the struck part's factor on a character (FUN_00125940); the victim's own step and damage-type
//!    factor come as the hit lands (play_damage.rs). The distance to the hit is written back (the
//!    range if nothing was met) and FUN_002317e0 places the flight effect, the beam, at the muzzle
//!    (FUN_002312e0) when the weapon's tracer counter (+0x290, reloaded from the bullet's h_eeb9e75a) is
//!    0: every shot here, the gap being 0; its user parameter is the length, at most 200 m, over 200
//!    (`beam_line`).
//!  - **After the shot** (FUN_0022f2a0): the muzzle index moves on (FUN_0022f5e0: the two barrels
//!    alternate), the fire sound (FUN_002326e0: a rumble by its look, not played), the muzzle effect
//!    (FUN_0022f170: every shot, the weapon's rate 10 being its effect rate 10, then its sound h_f06a5d1b
//!    from the muzzle). All the demo's `fire_frames` does for a bolt turret too (play_turret_gun.rs).
//!  - **Whose shot** (FUN_00230040 with no holder): the hit record's attacker is 0 (it writes 0 to hit+0x34,
//!    0x23018d-0x230194) and its player slot the weapon's item controller's, or 0: the turret's own AI has
//!    none. So no character is the attacker: no friendly-fire x0.7 (FUN_0022c4d0 doesn't ask FUN_0004b9c0 of
//!    a null attacker, 0x22c8ac-0x22c8b1), no killer for a death (FUN_00157070 drops what isn't a character),
//!    the victim's brain learns no shooter. (A bolt's attacker is the turret object, not null: the game's
//!    brain handler leaves a null one alone, 0x3e8ee-0x3e8f0, and posts EVT_DAMAGED_NO_ENEMIES for an object,
//!    0x3e8fc-0x3e93b: #540. The demo tells them apart since #549: `Strike::ray` here, `Hit::ray`,
//!    `Cause::null_attacker`.) The demo's rule is the bolts' own
//!    (`bolts::Launcher`, #492, #494): `TurretRay::owner` None on the turret's own AI, and the operator's
//!    body standing in for the turret where a player runs it (the ray never meets the body: it is
//!    the shooter). `Strike::turret` is set on both, so a ray's hit takes no friendly x0.7 either, whatever the
//!    body's side (#494: `damage::Hit::share`, the same as a bolt's).
//!
//! **The demo's** (`fire_frames` makes a `TurretRay` for each shot, `resolve` deals it): after the turrets'
//! own weapon step (play_turret_ai.rs `drive` for the AI, play_turret_gun.rs `gunner` for a session) in the
//! same frame of the turrets' schedule (`TurretUpdate`), so the ray is found and dealt in the frame of its
//! shot as the game does. What it meets is the nearest of the world's ray (`world::arena().ray_shot`:
//! terrain and objects, the level's blockers left out) and the characters and Sentries on its line
//! (`bolts::sweep`: the same sweep a bolt makes), dealt through `bolts::deal` (a character's hurt, a
//! world hit's effect, debris, sound and hole, a breakable's damage, a Sentry, a body on the ground)
//! with `Strike::turret` set. The beam is the weapon's flight effect drawn as a character's instant ray's
//! is, a `Projectile` whose shot has `hit` off (play.rs `projectiles`: the beam's effect placed once along
//! the ray; its splash at a liquid's surface; the world's hit was dealt here).
//!
//! Not done: FUN_002318e0's push on a loose object (the demo's loose pickups are knocked by the lines of
//! the sweeps, `bolts::Sweeps`, cleared at the start of each `Update`: a ray dealt in `TurretUpdate` would
//! leave its line to the next `Update`'s clearing, so a turret's ray moves no pickup, where a bolt's
//! sweeps do); the squad's and the enemies' reactions to a shot that is no character's (play.rs reads
//! the characters' shots, as for a bolt turret's); the ocean's trail along the ray under a liquid
//! (play.rs `projectiles`); the turret's own body being left out of the world query (the ray starts at
//! the muzzle, on the barrel: see viewer/docs/play/turrets.md for what it meets there).
//!
//! `BF_SHOT_LOG=1` prints each ray's hit (what, how far, the roll and the falloff) or that it went on
//! to its range, with the shooter and the muzzle.

use super::bolts::{self, Strike};
use super::damage::Difficulty;
use super::turrets::{self, TurretUpdate};
use super::*;

/// One instant ray a turret's weapon let off in this frame (`turret_gun::fire_frames`), waiting for
/// `resolve` to find and deal what it meets: the shot as the game's FUN_002317e0 reads it from the
/// weapon (the muzzle's point and aim, the bullet's range and effects, the Damage), and who fired it,
/// as a bolt's launcher says (`bolts::Launcher`).
#[derive(Component)]
pub(super) struct TurretRay {
    /// the ray: its origin the muzzle, its `dir` the shot's way after the accuracy's turn, its `range`
    /// the bullet's range (the data's: no holder), `dist` that range until `resolve` finds the hit
    pub shot: Shot,
    /// the shooter as the demo's hits need one: None for a turret on its own AI (nobody is skipped by
    /// the ray, nobody is named by the hit), the operator's body while a player runs the turret
    pub owner: Option<Who>,
    /// the turret's team (the demo's): with an owner it only makes `Hit::friendly` say whether the
    /// victim is of the operator's side, which keeps a friend's brain from learning the body as its
    /// attacker (play.rs `land_player_shot` and `land_ai_shot`); no share is taken from it, a ray's
    /// hit taking none (`Hit::share`, #494)
    pub team: u8,
    /// whether the shooter is the controlled character (the hit lands as the player's shots do)
    pub human: bool,
    /// the turret's object name (the log)
    pub turret: u32,
    /// the muzzle it left from (the log)
    pub muzzle: usize,
}

/// The rays' system: after the turrets' weapon steps (the AI's, `turret_ai::AiUpdate`, which is itself after
/// the session's `gunner`) and before the slew, in the turrets' schedule, so the rays a turret let off
/// this frame are dealt in it.
pub fn plugin(app: &mut App) {
    app.add_systems(TurretUpdate, resolve.after(super::turret_ai::AiUpdate).before(turrets::slew_turrets).run_if(in_state(AppState::Playing)));
}

/// The turrets' rays of this frame, each found and dealt (see the module notes): the nearest thing on its
/// line within its range, dealt at once through the damage handler with a roll of its own, and the shot
/// drawn as far as it went. The entity goes in the frame it is made.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn resolve(mut commands: Commands, rays: Query<(Entity, &TurretRay)>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
           mut game: ResMut<GameData>, mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
           (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
           (mut chance, mut holes, mut mines, mut objects): (ResMut<GameRandom>, ResMut<super::fx::HoleRequests>,
                                                            ResMut<super::sentry::MineTargets>, ResMut<super::scenery::ObjectHits>),
           difficulty: Res<Difficulty>, test: Option<Res<super::testmap::TestMap>>, camera: Query<&GlobalTransform, With<MainCamera>>) {
    if rays.is_empty() {
        return;
    }
    let log = std::env::var("BF_SHOT_LOG").is_ok();
    let listener = camera.iter().next().map(|c| c.translation());
    let instant_kill = test.as_ref().is_some_and(|t| t.instant_kill);
    for (e, r) in &rays {
        commands.entity(e).despawn();
        let s = r.shot;
        let now = player.sim_time;
        // what the ray meets first (FUN_00230040: the world query over the range, the shooter's own body
        // left out: the operator's, standing in for the turret, by `owner`)
        let met = {
            let units: Vec<&Player> = std::iter::once(&*player).chain(squad.0.iter()).collect();
            bolts::sweep(s.origin, s.dir, s.range, r.owner, None, &units, &mines, &[])
        };
        let reach = met.map_or(s.range, |m| m.t);
        match met {
            Some(m) => {
                // the hit's own roll (FUN_0022c4d0 -> FUN_0022c940: the Damage min..max, the game's
                // random state; no holder's skill or power-up), times the falloff at the distance
                // over the range (FUN_00223780; the Damage's mode 0 is full damage)
                let (lo, hi) = shot_rolls(&s);
                let roll = lo + (hi - lo) * chance.unit();
                let falloff = s.falloff_at(m.t);
                let strike = Strike { shot: &s, owner: r.owner, team: r.team, human: r.human, turret: true, ray: true, roll, skill: 1.0, power: 1.0, falloff };
                let what = bolts::deal(&mut commands, &mut game.0, ale.as_deref_mut(), &mut images, &mut materials, &strike, m, s.origin, s.dir,
                                       &mut player, &mut squad, &mut chance, &mut holes, &mut mines, &mut objects, &difficulty, listener, instant_kill);
                if log {
                    println!("t={now:.2} ray of turret h_{:08x} (muzzle {}) from {:.2} along {:.3}: {what} {:.1} m out, roll {roll:.2} x falloff {falloff:.2}",
                             r.turret, r.muzzle, s.origin, s.dir, m.t);
                }
            }
            None if log => println!("t={now:.2} ray of turret h_{:08x} (muzzle {}) from {:.2} along {:.3} goes on to its full range, {:.1} m",
                                    r.turret, r.muzzle, s.origin, s.dir, s.range),
            None => {}
        }
        // the shot as drawn: as far as it went, its hit dealt (`hit` off: play.rs `projectiles` only places
        // its beam and splashes at a liquid's surface)
        commands.spawn((Transform::from_translation(s.origin).looking_to(s.dir, Vec3::Y), Visibility::default(),
                        Projectile { shot: Shot { dist: reach, hit: false, body: false, ..s }, travelled: 0.0, started: false, wait: 2 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// m03_b's turret weapon as the ray's `Shot` is made from it (`fire_frames`): the data's Damage max 20 and
    /// min 25 (`damage` and `damage_min`, in that order of the shot's [min, max]), taken as the roll's ends.
    fn m03b_shot() -> Shot {
        Shot { weapon: 0, origin: Vec3::ZERO, dir: Vec3::Z, dist: 100.0, hit: false, speed: INSTANT_SHOT, flight: 0x142f_d447, hit_fx: 0xf23a_93ad,
               damage: [25.0, 20.0], damage_type: 1, ammo: 1, decal: 0, normal: -Vec3::Z, breakable: None, struck_pose: None, falloff: 0, range: 100.0, bolt: false,
               body: false, pass: false, scoped: false, past_ride: false }
    }

    /// The roll of m03_b's ray: the Damage's 25 and 20 (written min 25, max 20 in the data) make a draw of
    /// 20 to 25 (`launch`'s and `resolve`'s lerp, FUN_0022c940), the falloff mode 0 leaving it whole at any
    /// distance up to the range and the roll as recorded.
    #[test]
    fn the_ray_rolls_20_to_25_with_no_falloff() {
        let s = m03b_shot();
        let (lo, hi) = shot_rolls(&s);
        let mut chance = GameRandom(1);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for _ in 0..2000 {
            let roll = lo + (hi - lo) * chance.unit();
            least = least.min(roll);
            most = most.max(roll);
        }
        assert!(least >= 20.0 && most <= 25.0, "{least}..{most}");
        assert!(least < 20.2 && most > 24.8, "the draws cover the range: {least}..{most}");
        for t in [0.0, 1.0, 50.0, 99.9, 100.0] {
            assert_eq!(s.falloff_at(t), 1.0, "at {t} m");
        }
    }
}
