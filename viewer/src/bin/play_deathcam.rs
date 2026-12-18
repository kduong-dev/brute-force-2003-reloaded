//! What a death of the character you control does besides its camera (#249; the camera is
//! play_camera.rs `update_dead`: the game's one death camera, the dead character's own follow
//! camera in its "target is dead" mode, run through the same rig as a living one):
//!
//! * the frame the character dies the scope ends at once (FUN_00112830 leaves it through
//!   FUN_001249b0): no zoom easing out, the body not hidden as in the scope, the view unzoomed, and a
//!   squad switch picked just before is dropped, so the 4 s run in full;
//! * at 3.5 s the next living squad member's name pops on over the view (the squad switch's label:
//!   the select widget's death countdown, FUN_000c9170, 3.5 s from the death), and at exactly 4.0 s
//!   (3.5 s and the hand-over countdown FUN_000c90c0's 0.5 s) the squad switch (`squad_control`)
//!   hands control over, the label growing and fading across the cut. Reference recording
//!   `Friendly Fire 2 + Death Cam.mp4`: Brutus dies at frame 1700 (28.333 s), the cut to Hawk is
//!   frame 1940 (32.333 s).
//!
//! With nobody left to hand over to (the whole squad down, #41, or a lone character in deathmatch
//! or on the test map) the camera is the same orbit and goes on: through the squad-dead
//! countdown and the end fade to the end camera in a mission (play_mission.rs), or to the test map's
//! respawn (play_testsquad.rs; also a campaign mission in a test session, the map editor's, #615,
//! where the squad's death doesn't end the level). The game starts it for every death of a character with a follow
//! camera, whoever is left (FUN_00112830 at 0x112994-0x1129a9 asks for it with no test of the squad).
//!
//! `BF_DEATHCAM_LOG=1` prints a line a frame while the controlled character is dead (see `log`);
//! `BF_TEST_DIE=<s>` (play.rs `squad_control`) kills the player once.

use super::*;

/// Seconds from the death to the cut to the next member (reference recording: the health bar
/// empties at 28.333 s and the cut to Hawk is at 32.333 s).
const DEATH_CAM_TIME: f32 = 4.0;
/// Seconds after the death at which the next member's name pops on over the death camera
/// (reference recording: "HAWK" appears at 31.833 s).
const DEATH_LABEL_AT: f32 = 3.5;

/// The death being waited out: whose it is and the seconds since (the game's clock for it, which
/// stands under a pause).
struct Death {
    character: usize,
    t: f32,
}

/// The state of the controlled character's death, if it is dead: kept so a death starts its parts
/// once and the label and the hand-over run on its clock.
#[derive(Resource, Default)]
pub(super) struct DeathCam {
    death: Option<Death>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<DeathCam>()
        .add_systems(OnEnter(AppState::Playing), (|mut commands: Commands| commands.insert_resource(DeathCam::default())).after(setup))
        .add_systems(Update, death_cam.after(projectiles).before(update_hud).run_if(in_state(AppState::Playing)));
}

/// The next living squad member control passes to (the same choice as before: the first in the
/// squad's order), one in the world (not waiting for its spawn-trigger: `Player::absent`, #222).
fn next_member(squad: &Squad) -> Option<usize> {
    squad.0.iter().find(|m| !m.dead && !m.absent && m.in_squad() && m.loaded.is_some()).map(|m| m.character)
}

/// The controlled character's death: its first frame ends the scope and drops a switch picked just
/// before; at DEATH_LABEL_AT the next member's name is put up and at DEATH_CAM_TIME the squad switch
/// takes over (a hair under the remaining time, so the swap lands on the DEATH_CAM_TIME frame). With
/// nobody left there is no label and no switch, and the death goes on. Runs after `projectiles`, so a
/// blast's kill is seen on the frame the health bar empties. The view is not this system's: the camera
/// of a dead character is `play_camera.rs`'s, which `follow_camera` runs from the first frame it sees
/// the character dead (a kill that lands after it in the frame gets its view the next frame, as
/// take05's did against its HUD).
#[allow(clippy::too_many_arguments)]
pub(super) fn death_cam(time: Res<Time>, mut state: ResMut<DeathCam>, mut player: ResMut<Player>, squad: Res<Squad>,
                        mut cam: Query<&mut Projection, With<MainCamera>>, mut vis: Query<&mut Visibility>) {
    let dt = frame_dt(&time);
    // (the map editor's stand-in counts as dead: it has no body and no camera of its own)
    let dead = player.dead && !player.stand_in;
    if !state.death.as_ref().is_some_and(|d| dead && d.character == player.character) {
        state.death = None;
    }
    if !dead {
        return;
    }
    let first = state.death.is_none();
    if first {
        // the death frame: a switch picked just before is dropped (the hand-over is the death's own,
        // at its end), and the scope is gone at once: no zoom easing out, the body not hidden as in
        // the scope
        player.select = None;
        player.scope = 0.0;
        player.zoom = 1.0;
        player.scope_level = 0;
        if let Some(Ok(mut v)) = player.loaded.as_ref().map(|l| vis.get_mut(l.root)) {
            *v = Visibility::Inherited;
        }
        // (the view follow_camera set this frame, if it ran, was the scope's: unzoomed now)
        if let Ok(mut projection) = cam.single_mut() {
            if let Projection::Perspective(pp) = projection.as_mut() {
                let fov = fov_at(1.0);
                if (pp.fov - fov).abs() > 1e-4 {
                    pp.fov = fov;
                }
            }
        }
        state.death = Some(Death { character: player.character, t: 0.0 });
    }
    let Some(death) = state.death.as_mut() else { return };
    // (the select widget's death countdown holds while the world's cutscene bit is set, FUN_000c9170 at 0xc91ac: no
    // member is put up or handed over through a squad deathmatch's round banner, #800)
    if !first && !script::in_cutscene() {
        death.t += dt;
    }
    let t = death.t;
    log(&player, t);
    // the next member's name, then the cut (squad_control counts the rest down and swaps): none
    // while nobody is left (the rest may die meanwhile: then the camera simply goes on)
    if t >= DEATH_LABEL_AT - 1e-4 && player.select.is_none() {
        if let Some(c) = next_member(&squad) {
            player.select = Some((c, (DEATH_CAM_TIME - t - 1e-3).max(0.0)));
        }
    }
}

/// BF_DEATHCAM_LOG=1: a line a frame while the controlled character is dead, the time since the
/// death, the camera, the pivot it was made with (the node's place on the death frame) and the
/// smoothed pivot it hangs from, the eased distance and the wall test's step, the feet, and any switch
/// under way. The camera's x and z against the feet's are the 15 Hz watch logs' columns
/// (todo/28-tutorial take05 / take10: `camx`, `camz`, `x`, `z`) for a circle fit.
fn log(p: &Player, t: f32) {
    if std::env::var("BF_DEATHCAM_LOG").is_err() {
        return;
    }
    let Some((node, pivot)) = p.rig.dead_pivots() else { return };
    let (distance, wall) = p.rig.boom();
    let feet = p.position + Vec3::Y * (GROUND + p.height);
    println!("deathcam {} t {t:.3} cam {:.3} {:.3} {:.3} node {:.3} {:.3} {:.3} pivot {:.3} {:.3} {:.3} d190 {distance:.3} wall {wall:?} feet {:.3} {:.3} {:.3} select {:?}",
             CHARACTERS[p.character], p.rig.at.x, p.rig.at.y, p.rig.at.z, node.x, node.y, node.z, pivot.x, pivot.y, pivot.z, feet.x, feet.y, feet.z, p.select);
}
