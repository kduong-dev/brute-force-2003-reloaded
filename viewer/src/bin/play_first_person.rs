//! The first-person view (#268, **demo-own**: Brute Force is third-person and has no first-person
//! camera, the follow camera of play_camera.rs stays the default and the faithful view). The product
//! owner's option, toggled in play with P: the camera sits at the controlled character's eyes and
//! turns with the aim the demo already has, in one of two bodies the owner can compare
//! (viewer/docs/play/first-person.md):
//!
//!  - **`gun`**: the body is out of the picture (hidden as the follow camera hides it close to the
//!    camera and in the scope, `FirstPerson::hides_body`) and the game's own gun model hangs in front of
//!    the camera at a hip-fire place (`GRIP_AT`), aimed at the crosshair and moved by procedural motion
//!    only: a kick back and up with each shot, a bob while walking, a lag behind the turn, a dip for a
//!    reload and for what takes the hand off the gun (a switch, a throw, an item, a pickup), a rise as
//!    it comes into view, a draw back from a wall (`viewmodel`). No hand, no authored clip.
//!  - **`arms`**: the character's own third-person arms and gun with their real animations (the fire,
//!    reload, throw and switch clips), the head and the rest of the body left out of the picture (the
//!    forearms and hands are all that stay: `arms`, cut per triangle by bone). Seen from the game's own
//!    scope camera (`Source::Scope`): from the head the third person's poses hold the hands and the gun
//!    below the picture.
//!
//! **The eyes** (`FirstPerson::begin`): by default the game's head pivot (char+0x48c, the follow camera's
//! own: over the root node, the feet + the head bone's height, x 0.7 kneeling, no bob) lifted and moved
//! ahead a little, kept off a wall (`Source::Pivot`); the head's `los` hardpoint (`Source::Los`) and the
//! scope camera are the other two (BF_FIRST_PERSON_EYE). The follow camera's rig carries the camera
//! there with its boom run in to nothing (play_camera.rs `Eye`), so the view eases in and out by the
//! game's own ease, and the crosshair, the aim, the shots, the throws and the lock box see the camera
//! where the eyes are and change nothing of their own.
//!
//! **The rules** (the product owner's: "pick and document", #268):
//!  - P turns the view on and off, F7 changes the body (and turns the view on). They act in play,
//!    never in the map editor's edit mode (P is the scenery tool's there; on the test map the scenery
//!    menu opens on `\` in play, play_editor.rs `open_tools`), and not under a menu or a stopped clock.
//!  - The view is the demo's, not a character's: it stays through a squad hand-over (the new character is
//!    seen from its eyes, heading its own way) and a level switch.
//!  - **Suspended**, the game's own cameras showing, while a cutscene's camera is the view, the test
//!    tools' free camera is on, the character is dead (the death camera, or the follow camera on the
//!    body) or knocked down, or it isn't in the world. It resumes by itself after them, the camera
//!    easing back in.
//!  - The scope is the scope: scoping in takes the follow camera's scope view as it does (the body and
//!    the guns out of the picture, the field of view narrowed) and scoping out returns to the eyes.
//!  - The low-health blur (play_dof.rs) focuses on the crosshair's point in the view: its game focus,
//!    the hips' depth, is nothing from the eyes.
//!
//! **Not drawn into the body**: the camera is at the eyes, so the near plane is pulled in (`NEAR`) and the
//! body's fade by its cover of the screen, which flips between 1 and 0.5 with the pitch from inside it, is
//! held off. In `gun` the whole body is out of the picture (from `BODY_OUT` m of the head on the way in
//! and out); in `arms` the triangles the forearms and hands don't own are cut out of the meshes
//! (`arms`). No body shadow either way: a hidden body casts none, and the view-model's gun is kept out of
//! the shadow pass.
//!
//! **The shots** leave the view-model's muzzle in `gun` (`Player::view_muzzle`, play.rs `step_player`, as
//! they leave the eye along the crosshair's ray in the scope): toward what the crosshair is on, as always,
//! so the tracer starts where the flash is. In `arms` the muzzle is the hand's, as in the third person.
//!
//! Test hooks: `BF_FIRST_PERSON=gun|arms` starts in the view; `BF_TEST_FIRST_PERSON=<s>[,<s>...]` presses
//! P at those times of the controlled character's clock and `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7;
//! `BF_FIRST_PERSON_EYE=pivot|los|scope` and `BF_FIRST_PERSON_ARMS=clavicle|upper|forearm` pick the eyes
//! and the arms' cut; `BF_FIRST_PERSON_LOG=1` prints each change of state, each gun's fit and the eyes
//! and the gun twice a second.

use std::collections::HashMap;

use bevy::{
    pbr::NotShadowCaster,
    render::mesh::{skinning::SkinnedMesh, Indices, VertexAttributeValues},
};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::weapon::WeaponModel;

use super::*;

/// P turns the view on and off in play. **Moves to the action layer with #456** (the input epic
/// #455: an action's binding, with the pad's): bound to the key directly for now, as the demo's
/// other keys are. In a test session P is also the scenery tool's registry key (play_editor.rs
/// `TOOLS`); there it opens in edit mode only, and in play on `\` (`editor::SCENERY_PLAY_KEY`).
pub const KEY: KeyCode = KeyCode::KeyP;
/// The body of the view, `gun` or `arms`, changed in play (and the view turned on). A key no other of
/// the demo's reads. (#456 as above.)
pub const BODY_KEY: KeyCode = KeyCode::F7;

/// The near plane while the camera is at the eyes (m): the follow camera's is 0.1 (the levels'
/// clip-plane-near, play_camera.rs `NEAR`); the view-model's stock and the arms come closer than that
/// to the eyes. The projection is reverse-z with no far plane, so a closer one costs no precision.
/// The demo's choice.
const NEAR: f32 = 0.03;

/// The eyes (`Source::Pivot`, the default): the game's head pivot (char+0x48c, the follow camera's
/// own, `camera::pivot_with`: over the character's root, its feet + the head bone's height measured at
/// spawn, x 0.7 kneeling) with no bob and no turn of the head's, lifted EYE_UP and moved EYE_AHEAD along
/// the aim's heading. The pivot is the head bone's origin, the base of the skull; the eyes are a little
/// over and ahead of it (the head's `los` hardpoint, h_0b51deb8, which only the AI reads, is 0.07 m over
/// the origin and 0.14 ahead for Tex, 0.09 and 0.12 for Flint, 0.07 and 0.11 for Hawk, 0.01 and 0.18 for
/// Brutus: todo/268 leads 1.3). The demo's choice: the leads' numbers for the three, rounded.
const EYE_UP: f32 = 0.07;
const EYE_AHEAD: f32 = 0.15;
/// How far short of a wall along the aim's heading the eyes are kept (m): a ray from the pivot's
/// along the heading, and the eyes' distance ahead held to what it leaves less this (the pre-#126
/// scope eye's guard, `camera_pose`'s EYE_CLEARANCE 0.25). The body's collision radius is 0.4 m, so
/// the pivot's own offset never meets it, but the `los` eye reaches 0.76 m (Brutus's head) and more
/// at a run.
const EYE_CLEARANCE: f32 = 0.25;
/// The time constant of the crouch's share of the head's height (s): the pivot goes to 0.7 of it with
/// a kneel at once, and the eyes take a quarter of a second to follow. The demo's choice.
const EYE_CROUCH_TIME: f32 = 0.10;
/// `Source::Los`: the eyes' height over the root node is the head's `los` hardpoint's, low-passed with
/// this time constant (s) so the stride's bob (10-15 cm at a run, 22 cm at Brutus's walk,
/// todo/268 leads 4.2) doesn't shake the camera; ahead of the root it is the idle's `los` and
/// the aim's heading, so the head's turn doesn't swing it. The demo's choice.
const LOS_FILTER: f32 = 0.10;

/// Where the right hand's grip is in the camera's space (m: right, up, ahead as -z), the gun held at the
/// hip, by the gun's class (`WeaponDef::weapon_type`: 0 a pistol, 1 a rifle, 2 a cannon): the demo's
/// choice, tuned by eye on the squad's guns at the game's 55.4 degrees down and 70 across 4:3. The
/// rifle's is the leads' starting offset, the grip of the game's own hold seen from its scope camera
/// (about 0.25 m right, 0.2-0.3 down, 0.5 ahead, todo/268 leads 4.4) drawn in a little and back, a
/// pistol's nearer (it is small) and a cannon's lower and further (the Minigun is a metre long and
/// 0.3 wide). The left hand's (Tex's second gun, the Kingman class's left-side gun) is its mirror.
const GRIP_AT: [Vec3; 3] = [Vec3::new(0.17, -0.17, -0.45), Vec3::new(0.20, -0.23, -0.60), Vec3::new(0.22, -0.30, -0.74)];
/// The grip's move with the gun raised (a shot lately, the right mouse held, a skill holding the gun
/// up): in toward the middle and up, 3 cm each. The demo's choice.
const RAISED_SHIFT: Vec3 = Vec3::new(-0.03, 0.03, 0.0);
/// How far from the eyes the barrel is aimed at the crosshair's ray (m): the gun points where the
/// crosshair's ray is at the distance the crosshair is on, held between these (the muzzle is a few
/// tens of centimetres off the ray, so the nearer the more it toes in). The demo's choice.
const CONVERGE: (f32, f32) = (6.0, 40.0);
/// How fast the barrel's convergence follows the crosshair's distance (per second): a pillar passing
/// the crosshair doesn't shake the gun. The demo's choice.
const CONVERGE_RATE: f32 = 6.0;

/// The kick with a shot (`Player::recoil`, 1 at the shot and falling by exp(-16 t)): back toward the
/// camera, m, and the muzzle's rise, rad. The demo's choice (the third person's kick along the barrel
/// is 4 cm, play.rs `weapon_fx`).
const KICK_BACK: f32 = 0.05;
const KICK_UP: f32 = 0.05;

/// The walk bob: it runs at BOB_HZ.0 + BOB_HZ.1 x the ground speed cycles a second (a cycle is two
/// steps: the squad's clips step 1.6-3 times a second at their run), its amplitude (m: across, up) up to
/// the ground speed BOB_FULL (m/s), 1.5 times that at a sprint. The demo's choice.
const BOB_HZ: (f32, f32) = (0.7, 0.12);
const BOB_AMPLITUDE: Vec2 = Vec2::new(0.008, 0.012);
const BOB_FULL: f32 = 6.0;
/// The breathing at rest: a slow rise and fall, m and Hz. The demo's choice.
const BREATH: (f32, f32) = (0.002, 0.4);
/// The lag behind the turn: the aim's rate of turn (rad/s) times LAG_PER_RATE (s) is how far the gun
/// stays behind it (rad), held to LAG_MAX, and closes by LAG_TIME (s); the same in metres across
/// (LAG_SHIFT m a radian). The demo's choice.
const LAG_PER_RATE: f32 = 0.018;
const LAG_MAX: f32 = 0.08;
const LAG_TIME: f32 = 0.07;
const LAG_SHIFT: f32 = 0.35;

/// The gun's dip when the hand is off it (a switch, a throw, an item's use, a pickup's, a skill's
/// toggle, no gun in hand between a switch's drop and grab): where it goes (m) and the muzzle's turn
/// down (rad), and how fast it gets there (the time constant, s). The demo's choice.
const DIP_SHIFT: Vec3 = Vec3::new(0.05, -0.36, 0.10);
const DIP_TURN: f32 = -0.30;
const DIP_TIME: f32 = 0.08;
/// A reload's dip, by the progress of the reload clip: down over RELOAD_DOWN s, held, up over the last
/// RELOAD_UP s; at its deepest the gun is lowered and tipped up and to the left, as the magazine is
/// changed (m and rad). The demo's choice (the clip's own length is the game's: `Loaded::reload_clips`).
const RELOAD_DOWN: f32 = 0.20;
const RELOAD_UP: f32 = 0.25;
const RELOAD_SHIFT: Vec3 = Vec3::new(-0.07, -0.27, 0.08);
const RELOAD_TIP: f32 = 0.30;
const RELOAD_ROLL: f32 = 0.55;
/// The gun comes up from below when the view takes it over (the camera's arrival at the eyes, the
/// end of the scope, a hand-over): over RISE_TIME s from RISE_FROM m low. The demo's choice.
const RISE_TIME: f32 = 0.22;
const RISE_FROM: f32 = 0.30;

/// The gun's clearance from a wall: its length ahead of the eyes and this much more (m) must fit in
/// the room the camera's forward ray leaves, else the gun is drawn back toward the camera by the
/// difference, at most RETRACT_MAX (m), so it doesn't poke through (the muzzle, where the shots
/// leave, stays in front of the wall). It closes by RETRACT_TIME s. The demo's choice.
const WALL_MARGIN: f32 = 0.06;
const RETRACT_MAX: f32 = 0.34;
const RETRACT_TIME: f32 = 0.05;
/// How far the wall test looks (m).
const WALL_LOOK: f32 = 3.0;

/// The gun view takes the body out of the picture while the camera is within this distance (m) of the
/// head on its way in and on its way out, before it is inside the body (the follow camera's own rule hides
/// it only 0.25 m from its pivot, and the camera would show the head's and the chest's insides for a frame
/// or two). The demo's choice.
const BODY_OUT: f32 = 1.0;

/// The log's interval (s of the controlled character's clock).
const LOG_EVERY: f32 = 0.5;

/// The body the view draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// the gun alone, procedurally moved
    Gun,
    /// the character's own arms and gun, animated
    Arms,
}

impl Body {
    /// The hook's name for it (`BF_FIRST_PERSON`), and the log's.
    fn name(self) -> &'static str {
        match self {
            Body::Gun => "gun",
            Body::Arms => "arms",
        }
    }

    /// The other one (F7).
    fn other(self) -> Body {
        match self {
            Body::Gun => Body::Arms,
            Body::Arms => Body::Gun,
        }
    }
}

/// Where the eyes are taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// the game's head pivot, lifted and moved ahead a little: no bob (the default of the gun view)
    Pivot,
    /// the head's `los` hardpoint, the AI's eyes (`LOS`), its height low-passed
    Los,
    /// the game's own scope camera, 0.5 m behind a point 0.5 m over the hips (`camera::SCOPE_PIVOT`,
    /// `SCOPE_BOOM`; 0x12887f-0x128ebe: the one first-person-like view the game has): from the head the
    /// hands and the gun of the third person's poses are below the picture, from here they are in the
    /// lower right of it (todo/268 leads 4.3). The default of the arms view
    Scope,
}

impl Source {
    /// BF_FIRST_PERSON_EYE=pivot|los|scope (a test hook: the leads' candidates B, A and C, todo/268
    /// leads 4.1); None leaves it to the body.
    fn from_env() -> Option<Source> {
        match std::env::var("BF_FIRST_PERSON_EYE").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("pivot") => Some(Source::Pivot),
            Some("los") => Some(Source::Los),
            Some("scope") => Some(Source::Scope),
            _ => None,
        }
    }

    /// The eyes of a body: the head pivot for the gun alone, the game's scope camera for the arms (from the
    /// head they are out of the picture).
    fn of(body: Body) -> Source {
        match body {
            Body::Gun => Source::Pivot,
            Body::Arms => Source::Scope,
        }
    }
}

/// The head's line-of-sight hardpoint, `los` (h_0b51deb8, recovered by hashing: todo/268 leads 1.3): a
/// point and a frame on every head part, in the head bone's frame, which the AI's field-of-view test
/// takes its look from (0x3d300). The squad's four have one.
const LOS: u32 = 0x0B51_DEB8;

/// A gun the view-model holds: its weapon entity (re-parented under the camera's rig), which weapon
/// of the character it is, which hand, and the meshes under it given `NotShadowCaster` for it (the
/// body that would cast the gun's shadow is hidden; a floating gun's shadow at the player's feet
/// isn't wanted), to take it off again when the gun goes back to the hand.
#[derive(Clone, Debug)]
struct Held {
    gun: Entity,
    weapon: usize,
    left: bool,
    unshadowed: Vec<Entity>,
}

/// A gun's size in its own frame (m): how far its model reaches ahead of its grip along the barrel
/// (its vertices' largest extent that way), which the wall test keeps clear of what's ahead of the
/// camera.
#[derive(Clone, Copy, Debug)]
struct Fit {
    reach: f32,
    /// the gun's up in its own frame (a unit vector)
    up: Vec3,
}

/// The first-person view's state: what is asked for (the keys, the hooks), what is seen this frame,
/// the eyes' filter and the view-model's motion.
#[derive(Resource)]
pub struct FirstPerson {
    /// the view is asked for (P, BF_FIRST_PERSON)
    on: bool,
    /// the body it draws (F7, BF_FIRST_PERSON)
    body: Body,
    /// this frame: the controlled character is seen from its eyes, in this body (`begin`)
    seen: Option<Body>,
    /// the gun-alone view-model is up this frame (`settle`): the body hidden, the camera at the eyes
    /// and not scoped
    shown: bool,
    /// the view was turned off in the gun body and the camera hasn't yet come out of the body (BODY_OUT)
    leaving: bool,
    /// where the eyes are taken from, if a hook says (BF_FIRST_PERSON_EYE); else by the body (`Source::of`)
    source: Option<Source>,
    /// the character the eyes follow (its root entity), the crouch's share of the head's height eased
    /// (`Source::Pivot`) and the `los` point's height over its root node, filtered (`Source::Los`)
    owner: Option<Entity>,
    crouch: f32,
    head_y: f32,
    /// the character whose guns the view-model holds (its root), and the guns held
    holder: Option<Entity>,
    held: Vec<Held>,
    /// the camera's view-model rig (a child of the camera: where the guns are placed in the
    /// camera's space)
    rig: Option<Entity>,
    /// how far ahead of the root node the idle's `los` point is (m, along the heading), for the owner
    los_ahead: f32,
    /// the guns' fits, by weapon definition
    fits: HashMap<u32, Fit>,
    /// the view-model's motion: the bob's phase, the aim's last place, the lag behind the turn (yaw,
    /// pitch), the dip (0 gun up, 1 down), the raised share, the rise from below (0 low, 1 up), the
    /// wall's push back (m) and the convergence distance
    phase: f32,
    last_aim: Vec2,
    lag: Vec2,
    dip: f32,
    raised: f32,
    rise: f32,
    retract: f32,
    converge: f32,
    /// the hooks' presses done, and the log's next time
    presses: (usize, usize),
    log_at: f32,
    /// the arms view's mesh filter
    arms: arms::Filter,
}

impl Default for FirstPerson {
    /// Off, the `gun` body; `BF_FIRST_PERSON=gun|arms` turns it on in that body.
    fn default() -> Self {
        let start = std::env::var("BF_FIRST_PERSON").ok().map(|v| v.trim().to_ascii_lowercase());
        let body = if start.as_deref() == Some("arms") { Body::Arms } else { Body::Gun };
        FirstPerson {
            on: matches!(start.as_deref(), Some("gun" | "arms")), body, seen: None, shown: false, leaving: false, source: Source::from_env(), owner: None, crouch: 1.0,
            head_y: 0.0, holder: None, held: vec![], rig: None, los_ahead: 0.0, fits: HashMap::new(), phase: 0.0, last_aim: Vec2::ZERO, lag: Vec2::ZERO, dip: 0.0,
            raised: 0.0, rise: 1.0, retract: 0.0, converge: CONVERGE.1, presses: (0, 0), log_at: 0.0, arms: arms::Filter::default(),
        }
    }
}

/// The plugin: the keys, before the follow camera places the eyes, and the view-model, after the
/// guns have been placed (`update_weapons`) and before the shots' effects (`shot_fx`) are spawned on
/// them.
pub fn plugin(app: &mut App) {
    let playing = in_state(AppState::Playing);
    app.init_resource::<FirstPerson>()
        .add_systems(Update, reap.before(follow_camera).run_if(playing.clone()))
        .add_systems(Update, toggle.after(read_input).before(follow_camera).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, viewmodel.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, arms::apply.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))));
}

/// The guns of a body that has gone go with it. The gun view-model's weapon entities hang under the camera's
/// rig, not under their character's body, so a body despawned from outside (the map editor's edit mode takes
/// the squad's bodies out of the world, a restart or a respawn makes new ones, a level's end clears the map)
/// would leave them in front of the camera. Runs in every mode, so the edit mode's camera has none.
fn reap(mut commands: Commands, mut fp: ResMut<FirstPerson>, bodies: Query<(), With<Transform>>) {
    let Some(holder) = fp.holder else { return };
    if bodies.contains(holder) {
        return;
    }
    for held in fp.held.drain(..) {
        if let Ok(mut gun) = commands.get_entity(held.gun) {
            gun.despawn();
        }
    }
    (fp.holder, fp.shown) = (None, false);
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("first person: the body the guns belonged to is gone, and they with it");
    }
}

/// The times a hook names (`<s>,<s>...`), in order.
fn times(var: &str) -> Vec<f32> {
    std::env::var(var).ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default()
}

/// The keys and the hooks: P turns the view on and off, F7 changes its body (and turns it on). Not
/// under a menu or a stopped clock (`paused`): the keys of a menu are the menu's. Not in the map
/// editor's edit mode (this system doesn't run there: P is the scenery tool's).
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut fp: ResMut<FirstPerson>, player: Res<Player>) {
    let now = player.sim_time;
    // (the hooks: each time once, in the controlled character's clock, as BF_TEST_JUMP's)
    let due = |at: &[f32], done: usize| at.iter().skip(done).take_while(|&&s| now >= s).count();
    let (on, body) = (times("BF_TEST_FIRST_PERSON"), times("BF_TEST_FIRST_PERSON_BODY"));
    let (turned, changed) = (due(&on, fp.presses.0), due(&body, fp.presses.1));
    fp.presses = (fp.presses.0 + turned, fp.presses.1 + changed);
    let mut flips = turned + keys.just_pressed(KEY) as usize;
    let mut swaps = changed + keys.just_pressed(BODY_KEY) as usize;
    if paused() {
        (flips, swaps) = (0, 0);
    }
    if flips % 2 == 1 {
        fp.on = !fp.on;
    }
    for _ in 0..swaps {
        fp.body = fp.body.other();
        fp.on = true;
    }
    if flips + swaps > 0 && std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("t={:.2} first person: {} ({})", now, if fp.on { "on" } else { "off" }, fp.body.name());
    }
}

/// Why the view can't be the character's eyes this frame, if it can't: the controlled character is
/// dead (the death camera, or the follow camera on the body), knocked down, not in the world or has no
/// body, a cutscene's camera or the test tools' free camera is the view (`blocked`).
fn suspended(p: &Player, blocked: bool) -> Option<&'static str> {
    if blocked {
        Some("another camera is the view")
    } else if p.stand_in || p.loaded.is_none() || p.absent {
        Some("no body in the world")
    } else if p.dead {
        Some("dead")
    } else if p.knock.is_some() {
        Some("knocked down")
    } else {
        None
    }
}

impl FirstPerson {
    /// The eyes this frame, if the controlled character is seen from them (before the follow camera
    /// places the camera): the view is on and nothing suspends it (`suspended`), and the character has
    /// been posed. `blocked`: another camera is the view. Sets `seen`; eases the crouch's share and
    /// filters the `los` height.
    pub fn begin(&mut self, p: &Player, game: &Game, blocked: bool, dt: f32) -> Option<camera::Eye> {
        // (turned off from the gun body: the body stays out of the picture until the camera is out of it)
        self.leaving = !self.on && (self.leaving || self.seen == Some(Body::Gun)) && camera::hides_body_within(p, BODY_OUT);
        self.seen = None;
        let l = p.loaded.as_ref()?;
        if !self.on || suspended(p, blocked).is_some() || p.last_world.is_empty() {
            self.owner = None;
            return None;
        }
        let heading = Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos());
        let fresh = self.owner != Some(l.root);
        self.owner = Some(l.root);
        let k = if fresh { 1.0 } else { 1.0 - (-dt / EYE_CROUCH_TIME).exp() };
        // (the crouch's share, eased: a kneel's pivot is at CROUCH_PIVOT of the height at once)
        let crouch = if camera::crouched(p) { camera::CROUCH_PIVOT } else { 1.0 };
        self.crouch = if fresh { crouch } else { self.crouch + (crouch - self.crouch) * k };
        let source = self.source.unwrap_or_else(|| Source::of(self.body));
        let (mut at, ahead) = match (source, l.model.hardpoints.get(&LOS)) {
            (Source::Scope, _) => {
                // the scope's rig (camera.rs `params`): over the hips and 0.5 m back along the aim, its height
                // filtered as the others' (a clip's root-height changes with the clip), kept off a wall behind
                let hips = missile::root_point(p) + Vec3::Y * camera::SCOPE_PIVOT;
                self.head_y = if fresh { hips.y } else { self.head_y + (hips.y - self.head_y) * (1.0 - (-dt / LOS_FILTER).exp()) };
                let pivot = Vec3::new(hips.x, self.head_y, hips.z);
                let back = camera::aim_turn(p) * Vec3::Z;
                let room = ray_hit(pivot, back, camera::SCOPE_BOOM + EYE_CLEARANCE).map_or(camera::SCOPE_BOOM, |t| t - EYE_CLEARANCE);
                self.seen = Some(self.body);
                return Some(camera::Eye { at: pivot + back * room.clamp(0.0, camera::SCOPE_BOOM) });
            }
            (Source::Los, Some(&(bone, hp))) => {
                // the `los` point over the root node, its height filtered and its place along the aim's
                // heading the idle's (the head swings and bobs, the eyes follow its height only)
                let local = p.last_world.get(bone)?.transform_point3(hp.point);
                if fresh {
                    self.los_ahead = -idle_point(l, game, bone, hp.point).z;
                }
                self.head_y = if fresh { local.y } else { self.head_y + (local.y - self.head_y) * (1.0 - (-dt / LOS_FILTER).exp()) };
                (p.position + Vec3::Y * (p.height + p.lift_now + self.head_y), self.los_ahead)
            }
            _ => (camera::pivot_with(p, self.crouch) + Vec3::Y * EYE_UP, EYE_AHEAD),
        };
        // (kept off a wall in the aim's way)
        let room = ray_hit(at, heading, ahead + EYE_CLEARANCE).map_or(ahead, |t| t - EYE_CLEARANCE).clamp(0.0, ahead);
        at += heading * room;
        self.seen = Some(self.body);
        Some(camera::Eye { at })
    }

    /// Whether the view is asked for (P, the hook): a hand-over's cut then goes to the new character's eyes,
    /// facing its own heading (play.rs `squad_control`).
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Whether the controlled character is seen from its eyes this frame (the camera is at them).
    pub fn is_seen(&self) -> bool {
        self.seen.is_some()
    }

    /// Whether the follow camera leaves the controlled character's body undrawn: its own rule
    /// (`camera::hides_body`: in the scope, or the camera at its near plane), except in the arms view,
    /// where the body stays (its arms: the rest is cut out of the mesh, `arms`) but for the scope.
    pub fn hides_body(&self, p: &Player) -> bool {
        match self.seen {
            Some(Body::Arms) => p.zoom > 1.0,
            Some(Body::Gun) => camera::hides_body_within(p, BODY_OUT),
            None if self.leaving => camera::hides_body_within(p, BODY_OUT),
            None => camera::hides_body(p),
        }
    }

    /// The near plane the camera has this frame: `NEAR` at the eyes, else the follow camera's.
    pub fn near(&self) -> f32 {
        if self.seen.is_some() { NEAR } else { PerspectiveProjection::default().near }
    }

    /// After the camera has been placed and before the guns are (play.rs `follow_camera`): whether the
    /// gun-alone view-model is up this frame. When it isn't, or it's another character's, the guns
    /// go back to their hands: every character's `weapon_dirty` set, which `weapon_fx` answers by
    /// placing each gun under its joint, and the muzzles cleared.
    pub fn settle(&mut self, commands: &mut Commands, player: &mut Player, squad: &mut Squad) {
        let up = self.seen == Some(Body::Gun) && camera::hides_body(player) && player.zoom <= 1.0
            && player.loaded.as_ref().is_some_and(|l| !l.weapon_dropped);
        let holder = player.loaded.as_ref().map(|l| l.root);
        if !self.held.is_empty() && (!up || self.holder != holder) {
            self.release(commands, player, squad);
        }
        if up && self.shown != up {
            // (the gun comes up from below)
            self.rise = 0.0;
        }
        self.shown = up;
    }

    /// Every gun back to where its character carries it: the view-model let go.
    fn release(&mut self, commands: &mut Commands, player: &mut Player, squad: &mut Squad) {
        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            u.weapon_dirty = true;
            u.view_muzzle = [None; 2];
        }
        for held in self.held.drain(..) {
            for e in held.unshadowed {
                if let Ok(mut c) = commands.get_entity(e) {
                    c.remove::<NotShadowCaster>();
                }
            }
        }
        self.holder = None;
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("first person: the guns back in their hands");
        }
    }

    /// Whether `gun` (a weapon entity) is held by the view-model: `weapon_fx` leaves it where the view
    /// puts it.
    pub fn holds(&self, gun: Entity) -> bool {
        self.held.iter().any(|h| h.gun == gun)
    }
}

/// Where a point of bone `bone` (its frame's `point`) is in a character's idle's first pose, in the
/// model's space (its -z ahead): the idle's `los` point, which the eyes' place ahead of the root node
/// is taken from (`Source::Los`). The bone's bind place without an idle.
fn idle_point(l: &Loaded, game: &Game, bone: usize, point: Vec3) -> Vec3 {
    let Some(idle) = l.clips.loco.idle.filter(|&c| c < l.model.anims.len()) else { return l.model.bind_pos[bone] + point };
    l.model.world(&l.model.pose(game, idle, 0.0, None, 0.0))[bone].transform_point3(point)
}

/// The camera-space rotation that turns a gun (its barrel along `barrel` in its own frame, its `up`
/// above it) so its barrel points along `aim` with no roll, about its grip: the gun's model frame to
/// the camera's. The gun's frame is (right, up, back) with back = -barrel and right = up x back.
fn gun_turn(aim: Vec3, barrel: Vec3, up: Vec3) -> Quat {
    let back = -barrel;
    let right = up.cross(back).normalize_or(Vec3::X);
    let up = back.cross(right);
    let own = Quat::from_mat3(&Mat3::from_cols(right, up, back));
    Transform::default().looking_to(aim, Vec3::Y).rotation * own.inverse()
}

/// The smoothstep of x within 0..1.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The reload's dip, 0..1, `t` s into a reload clip of `d` s: down over RELOAD_DOWN, up over the last
/// RELOAD_UP (a clip shorter than the two together dips and rises without a hold).
fn reload_dip(t: f32, d: f32) -> f32 {
    let (down, up) = (RELOAD_DOWN.min(d * 0.5), RELOAD_UP.min(d * 0.5));
    smooth(t / down) * (1.0 - smooth((t - (d - up)) / up))
}

/// A gun's fit (`Fit`): the model's extent ahead of its grip along its barrel, and which way is up in its
/// own frame: its muzzle hardpoint's +y (the barrel along -z). That holds for the squad's guns, the
/// Minigun's too; the grip's point isn't a guide to it, as it sits 4-5 cm to one side of the barrel's
/// line on every hand gun (the up the grip's offset gives is 21-26 degrees off the muzzle's, and the
/// guns drawn by the muzzle's are upright).
fn fit_of(game: &Game, def: &weapon::WeaponDef, muzzle: &Hardpoint, grip: Vec3, barrel: Vec3) -> Fit {
    let Ok(model) = WeaponModel::load(game, def.archetype) else { return Fit { reach: 0.3, up: Vec3::Y } };
    let mut reach = 0.0f32;
    for part in &model.parts {
        for g in &part.geosets {
            for v in &g.positions {
                let at = part.rotation * Vec3::from(*v) + part.offset;
                reach = reach.max((at - grip).dot(barrel));
            }
        }
    }
    let up = muzzle.rot * Vec3::Y;
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("first person fit: {} reach {reach:.3} m, grip {grip:.3}, muzzle {:.3}, barrel {barrel:.3}, up {up:.3}", def.label, muzzle.point);
    }
    Fit { reach, up }
}

/// The view-model's frame, after the guns have been placed in the hands (`update_weapons`): the guns
/// of the controlled character held under the camera's rig and moved. Only while the gun-alone view
/// is up (`FirstPerson::settle`).
#[allow(clippy::too_many_arguments)]
fn viewmodel(mut commands: Commands, time: Res<Time>, mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, game: Res<GameData>,
             camera: Query<Entity, With<MainCamera>>, children: Query<&Children>, parents: Query<&ChildOf>,
             meshes: Query<(), (With<Mesh3d>, Without<NotShadowCaster>)>, mut transforms: Query<&mut Transform>, mut visibility: Query<&mut Visibility>) {
    if !fp.shown {
        return;
    }
    let dt = frame_dt(&time);
    let fp = &mut *fp;
    let p = &mut *player;
    let Some(l) = p.loaded.take() else { return };
    let (eye, turn) = camera::view(p);
    // the camera's rig, under it (made again after a level's switch)
    let Ok(cam) = camera.single() else {
        p.loaded = Some(l);
        return;
    };
    let rig = match fp.rig.filter(|&r| transforms.get(r).is_ok()) {
        Some(r) => r,
        None => {
            let r = commands.spawn((Transform::IDENTITY, Visibility::Inherited, Name::new("first-person view-model"), ChildOf(cam))).id();
            fp.rig = Some(r);
            r
        }
    };
    fp.holder = Some(l.root);
    // the guns: the one in hand and the second hand's (Tex's berserk), each as the character holds it
    // (Kingman's only once its own hand has it and the hand is still, play_reach.rs, #410)
    let mut wanted: Vec<(usize, bool)> = vec![];
    if p.holding && !l.weapon_dropped {
        if l.weapons.get(p.weapon).is_some_and(|w| w.in_hand.is_some() && (l.reach.is_none() || hand_still(p, w, p.weapon))) {
            wanted.push((p.weapon, l.weapons[p.weapon].left));
        }
    }
    if let Some(s) = p.second {
        if l.weapons.get(s.weapon).is_some_and(|w| w.second_hand.is_some() && (l.reach.is_none() || hand_still(p, w, s.weapon))) {
            // (the other hand's)
            let main_left = wanted.first().map_or(false, |x| x.1);
            wanted.push((s.weapon, !main_left));
        }
    }
    // a gun that's no longer wanted goes back (its character's guns are placed afresh next frame:
    // hidden until then), or isn't the slot's any more (a weapon pickup's: the gun it let go lies in the
    // world, where it stays as it is, and the slot's new one is held next)
    let current = |h: &Held| wanted.iter().any(|w| w.0 == h.weapon && l.weapons.get(w.0).is_some_and(|x| x.entity == h.gun));
    let gone: Vec<Held> = fp.held.iter().filter(|h| !current(h)).cloned().collect();
    if !gone.is_empty() {
        for held in &gone {
            if parents.get(held.gun).is_ok_and(|p| p.parent() == rig) {
                if let Ok(mut v) = visibility.get_mut(held.gun) {
                    *v = Visibility::Hidden;
                }
            }
            for &e in &held.unshadowed {
                if let Ok(mut c) = commands.get_entity(e) {
                    c.remove::<NotShadowCaster>();
                }
            }
        }
        fp.held.retain(|h| !gone.iter().any(|g| g.gun == h.gun));
        p.weapon_dirty = true;
    }
    for &(weapon, left) in &wanted {
        let Some(w) = l.weapons.get(weapon) else { continue };
        if fp.holds(w.entity) {
            continue;
        }
        // taken up: under the rig, shown, its meshes out of the shadow pass
        let mut unshadowed = vec![];
        for e in children.iter_descendants(w.entity) {
            if meshes.contains(e) {
                commands.entity(e).insert(NotShadowCaster);
                unshadowed.push(e);
            }
        }
        // (its transform is set below, at once: a deferred one here would put the gun at the camera for the frame)
        commands.entity(w.entity).insert(ChildOf(rig));
        if let Ok(mut v) = visibility.get_mut(w.entity) {
            *v = Visibility::Inherited;
        }
        fp.held.push(Held { gun: w.entity, weapon, left, unshadowed });
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person: {} held in the {} hand", p.sim_time, w.def.label, if left { "left" } else { "right" });
        }
    }
    // ---- the motion ----
    let aim = Vec2::new(p.cam_yaw, p.cam_pitch);
    let rate = if dt > 0.0 { Vec2::new(wrap_angle(aim.x - fp.last_aim.x), aim.y - fp.last_aim.y) / dt } else { Vec2::ZERO };
    fp.last_aim = aim;
    // (a hand-over or a cut: the aim jumps, no lag)
    let rate = if p.rig.cut { Vec2::ZERO } else { rate };
    let k = |tau: f32| 1.0 - (-dt / tau).exp();
    let lag_to = (rate * LAG_PER_RATE).clamp(Vec2::splat(-LAG_MAX), Vec2::splat(LAG_MAX));
    fp.lag += (lag_to - fp.lag) * k(LAG_TIME);
    // the walk's bob, by the ground speed (not in the air)
    let speed = if p.action.airborne() { 0.0 } else { Vec2::new(p.last_velocity.x, p.last_velocity.z).length() };
    fp.phase = (fp.phase + dt * std::f32::consts::TAU * (BOB_HZ.0 + BOB_HZ.1 * speed)) % (std::f32::consts::TAU * 64.0);
    let sprint = if p.gait == Gait::Sprint { 1.5 } else { 1.0 };
    let bob = (speed / BOB_FULL).min(1.0) * sprint;
    // the hand off the gun: a dip toward below, a reload's by its clip
    let busy = !p.holding || p.switching.is_some() || p.throwing.is_some() || p.using.is_some() || p.gun_use.is_some() || p.skill.toggling.is_some();
    fp.dip += ((busy as u8 as f32) - fp.dip) * k(DIP_TIME);
    let reload = p.reloading.as_ref().map_or(0.0, |r| {
        let d = l.reload_clips[stance_of(&l, r.weapon)].as_ref().map_or(RELOAD_TIME, |c| c.duration);
        reload_dip(r.time, d)
    });
    let up = p.fire_state.raised() || p.skill.raised > 0.0 || p.aim;
    fp.raised += ((up as u8 as f32) - fp.raised) * k(0.12);
    fp.rise = (fp.rise + dt / RISE_TIME).min(1.0);
    let rise = 1.0 - smooth(fp.rise);
    // the barrel's aim: at the crosshair's ray where it's on something, held between CONVERGE
    let ray = camera::crosshair_local(p);
    let (cam, world_ray) = aim_ray(p);
    let on = ray_hit(cam, world_ray, CONVERGE.1).unwrap_or(CONVERGE.1).clamp(CONVERGE.0, CONVERGE.1);
    fp.converge += (on - fp.converge) * k(1.0 / CONVERGE_RATE);
    // the wall: how much room the camera's forward ray leaves
    let forward = turn * Vec3::NEG_Z;
    let room = ray_hit(eye, forward, WALL_LOOK).unwrap_or(WALL_LOOK);
    let mut muzzles = [None; 2];
    let mut most = 0.0f32;
    let guns: Vec<(Held, f32)> = fp.held.iter().map(|h| (h.clone(), 0.0)).collect();
    for (held, _) in &guns {
        let Some(w) = l.weapons.get(held.weapon) else { continue };
        let fit = *fp.fits.entry(w.def.name).or_insert_with(|| fit_of(&game.0, &w.def, &w.muzzle, w.grip, w.fire_dir));
        let side = if held.left { -1.0 } else { 1.0 };
        let grip_at = GRIP_AT[w.def.weapon_type.clamp(0, 2) as usize];
        let hand = Vec3::new(grip_at.x * side, grip_at.y, grip_at.z);
        let ahead = -grip_at.z + fit.reach;
        most = most.max(ahead + WALL_MARGIN - room);
        // the kick: this gun's (`Player::recoil`, the second hand's own)
        let kick = if held.weapon == p.weapon { p.recoil } else { p.second.map_or(0.0, |s| s.recoil) };
        let bobbed = Vec3::new((fp.phase).sin() * BOB_AMPLITUDE.x * bob * side, -(fp.phase * 2.0).cos().abs() * BOB_AMPLITUDE.y * bob, 0.0)
            + Vec3::Y * ((p.sim_time * std::f32::consts::TAU * BREATH.1).sin() * BREATH.0);
        let mut shift = hand + RAISED_SHIFT * Vec3::new(side, 1.0, 1.0) * fp.raised + bobbed;
        shift += Vec3::new(fp.lag.x * LAG_SHIFT, -fp.lag.y * LAG_SHIFT, 0.0);
        shift += Vec3::new(0.0, -RISE_FROM * rise, 0.0);
        shift += DIP_SHIFT * Vec3::new(side, 1.0, 1.0) * fp.dip + RELOAD_SHIFT * Vec3::new(side, 1.0, 1.0) * reload;
        shift.z += KICK_BACK * kick + fp.retract;
        // the barrel at the crosshair's ray as far off as it is on something, from where the muzzle is
        let target = ray * fp.converge;
        let from = shift + Vec3::NEG_Z * fit.reach;
        let barrel = (target - from).normalize_or(Vec3::NEG_Z);
        let mut turned = Quat::from_euler(EulerRot::YXZ, -fp.lag.x, -fp.lag.y, 0.0)
            * Quat::from_rotation_x(KICK_UP * kick + DIP_TURN * fp.dip + RELOAD_TIP * reload)
            * Quat::from_rotation_z(RELOAD_ROLL * reload * side);
        turned = turned * gun_turn(barrel, w.fire_dir, fit.up);
        let at = shift - turned * w.grip;
        if let Ok(mut tr) = transforms.get_mut(held.gun) {
            *tr = Transform { translation: at, rotation: turned, scale: Vec3::ONE };
        }
        // (the muzzle's place in the camera's space, for the shots: `Player::view_muzzle`, hand 0
        // the gun in hand and 1 the second)
        let hand_ix = if held.weapon == p.weapon { 0 } else { 1 };
        muzzles[hand_ix] = Some(at + turned * w.muzzle.point);
    }
    fp.retract += (most.clamp(0.0, RETRACT_MAX) - fp.retract) * k(RETRACT_TIME);
    p.view_muzzle = muzzles;
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() && p.sim_time >= fp.log_at {
        fp.log_at = p.sim_time + LOG_EVERY;
        println!("t={:.2} first person gun: eye {eye:.3} speed {speed:.2} dip {:.2} reload {reload:.2} kick {:.2} converge {:.1} room {room:.2} retract {:.3} muzzles {:?}",
                 p.sim_time, fp.dip, p.recoil, fp.converge, fp.retract, muzzles);
    }
    p.loaded = Some(l);
}

/// Where the controlled character's gun in `hand` (0 the gun in hand, 1 the second hand's) is in the
/// world as the view-model holds it, for a shot's muzzle (play.rs `step_player`): the camera's place
/// and this frame's aim turn the muzzle's place in the camera's space (`Player::view_muzzle`). None
/// unless that gun is drawn as the view-model.
pub fn muzzle(p: &Player, hand: usize) -> Option<Vec3> {
    let local = p.view_muzzle.get(hand).copied().flatten()?;
    let (eye, turn) = camera::view(p);
    Some(eye + turn * local)
}

/// The arms view: the character's own arms and gun, the head and the rest of the body left out of
/// the mesh. Each skinned mesh of the body keeps only the triangles whose vertices are skinned to
/// the arms by at least half (`ARMS_SHARE`): the upper arms, the forearms, the hands and the
/// fingers under them. The meshes are the character's own (`spawn_model` makes each geoset's), cut in
/// place, so the see-through copies and the refraction twins of play_stealth.rs, which share their
/// handles, are cut too, and put back whole when the view is left (or control passes).
mod arms {
    use super::*;

    /// How much of a vertex's skin weight must be on the arm bones for it to be the arm's, and so
    /// how many of a triangle's vertices (all three) for it to stay: the seam at the shoulder, where
    /// the skin blends into the torso's, is cut halfway. The demo's choice.
    pub const ARMS_SHARE: f32 = 0.5;

    /// Where the arms are cut: the bones whose subtrees stay (BF_FIRST_PERSON_ARMS=clavicle|upper|forearm, a
    /// test hook). The leads' two cuts are the clavicle and the upper arm (todo/268 leads 3.1); from the
    /// game's scope camera the upper arms hang beside the camera and fill its sides (the carry poses'
    /// sleeves, the shoulder's open end), so the default is the forearm: the forearms and hands (the
    /// elbow's open end shows only where the elbow is in the picture).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Cut {
        /// the clavicle and all under it: the shoulders' caps too
        Clavicle,
        /// the upper arm and all under it: from the shoulder's joint down
        Upper,
        /// the forearm and all under it (the default): the forearms and hands
        Forearm,
    }

    impl Cut {
        /// The bone's name by the Biped's (`Bip01 R UpperArm`: play_mirror_arm.rs `ARM`), side to put in.
        fn bone(self) -> &'static str {
            match self {
                Cut::Clavicle => "Clavicle",
                Cut::Upper => "UpperArm",
                Cut::Forearm => "Forearm",
            }
        }

        fn from_env() -> Cut {
            match std::env::var("BF_FIRST_PERSON_ARMS").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
                Some("clavicle") => Cut::Clavicle,
                Some("upper") => Cut::Upper,
                _ => Cut::Forearm,
            }
        }
    }

    /// The meshes cut and their triangles as they were, for putting them back.
    pub struct Filter {
        /// where the arms are cut
        cut_at: Cut,
        /// the body whose meshes are cut (its root entity)
        root: Option<Entity>,
        /// per cut mesh: its handle and its indices before
        cut: Vec<(Handle<Mesh>, Indices)>,
    }

    impl Default for Filter {
        fn default() -> Self {
            Filter { cut_at: Cut::from_env(), root: None, cut: vec![] }
        }
    }

    /// The bones of the arms: the cut's bone of each side and what hangs from it (the forearm, the hand and
    /// the fingers under an upper arm), by the Biped's names.
    pub fn bones(model: &Character, cut: Cut) -> Vec<bool> {
        let roots: Vec<usize> = ["R", "L"].iter()
            .filter_map(|side| model.bones.iter().position(|&b| b == h(&format!("Bip01 {side} {}", cut.bone())))).collect();
        (0..model.bones.len()).map(|mut b| loop {
            if roots.contains(&b) {
                break true;
            }
            match model.parent[b] {
                Some(p) => b = p,
                None => break false,
            }
        }).collect()
    }

    /// The indices that keep a mesh's arm triangles: those whose three vertices have `ARMS_SHARE` of
    /// their weight on `arm` bones (`joints` indexing `arm` by bone).
    pub fn arm_triangles(indices: &[u32], joints: &[[u16; 4]], weights: &[[f32; 4]], arm: &[bool]) -> Vec<u32> {
        let share = |v: usize| -> f32 {
            joints[v].iter().zip(weights[v]).filter(|(&j, _)| arm.get(j as usize).copied().unwrap_or(false)).map(|(_, w)| w).sum()
        };
        indices.chunks_exact(3).filter(|t| t.iter().all(|&v| share(v as usize) >= ARMS_SHARE)).flatten().copied().collect()
    }

    /// Cut the body's meshes to the arms while the view is the arms', and put them back whole at any
    /// other time (the other view, the view off or suspended, control passed to another character,
    /// or a new body). Hides the guns that aren't in a hand (stowed on the back or the hips) in the
    /// arms view: they hang off the body that isn't drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, children: Query<&Children>,
                 skins: Query<&Mesh3d, With<SkinnedMesh>>, mut meshes: ResMut<Assets<Mesh>>, mut visibility: Query<&mut Visibility>) {
        let root = player.loaded.as_ref().map(|l| l.root);
        let wanted = if fp.seen == Some(Body::Arms) { root } else { None };
        if fp.arms.root != wanted {
            // (the body that was cut is whole again, its stowed guns shown as `weapon_fx` places them;
            // a body that's gone leaves nothing to restore)
            if fp.arms.root.is_some() {
                for (handle, indices) in fp.arms.cut.drain(..) {
                    if let Some(mesh) = meshes.get_mut(&handle) {
                        mesh.insert_indices(indices);
                    }
                }
                for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
                    u.weapon_dirty = true;
                }
            }
            fp.arms.root = None;
            if let (Some(root), Some(l)) = (wanted, player.loaded.as_ref()) {
                let arm = bones(&l.model, fp.arms.cut_at);
                let mut kept = (0, 0);
                for e in children.iter_descendants(root) {
                    let Ok(handle) = skins.get(e) else { continue };
                    let Some(mesh) = meshes.get_mut(&handle.0) else { continue };
                    let (Some(Indices::U32(was)), Some(VertexAttributeValues::Uint16x4(joints)), Some(VertexAttributeValues::Float32x4(weights))) =
                        (mesh.indices().cloned(), mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).cloned(), mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT).cloned())
                    else { continue };
                    let now = arm_triangles(&was, &joints, &weights, &arm);
                    kept = (kept.0 + now.len() / 3, kept.1 + was.len() / 3);
                    mesh.insert_indices(Indices::U32(now));
                    fp.arms.cut.push((handle.0.clone(), Indices::U32(was)));
                }
                fp.arms.root = Some(root);
                if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
                    println!("first person arms: {} of {} triangles kept, {} meshes", kept.0, kept.1, fp.arms.cut.len());
                }
            }
        }
        // the guns that hang on the body, not in a hand: out of the arms view (the body they hang from
        // isn't drawn); `weapon_fx` shows them again when it places them
        if fp.seen == Some(Body::Arms) {
            let Some(l) = player.loaded.as_ref() else { return };
            for (i, w) in l.weapons.iter().enumerate() {
                let in_hand = (i == player.weapon && player.holding) || player.second.is_some_and(|s| s.weapon == i);
                if !in_hand {
                    if let Ok(mut v) = visibility.get_mut(w.entity) {
                        *v = Visibility::Hidden;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reload's dip: nothing at the clip's start and end, all of it held between the ramps, and a
    /// clip shorter than the two ramps together dips and rises without a hold.
    #[test]
    fn the_reload_dips_and_comes_back() {
        assert_eq!(reload_dip(0.0, 1.5), 0.0);
        assert!(reload_dip(RELOAD_DOWN, 1.5) > 0.99);
        assert!(reload_dip(0.75, 1.5) > 0.99);
        assert!(reload_dip(1.5 - RELOAD_UP * 0.5, 1.5) < 0.6);
        assert_eq!(reload_dip(1.5, 1.5), 0.0);
        // (a 0.2 s clip: the ramps are halves of it)
        let short = [0.0, 0.05, 0.1, 0.15, 0.2].map(|t| reload_dip(t, 0.2));
        assert_eq!(short[0], 0.0);
        assert!(short[2] > 0.99 || short[1] > 0.4);
        assert_eq!(short[4], 0.0);
    }

    /// A gun is turned about its grip so its barrel points along the aim and its up stays in the
    /// vertical plane of the aim (no roll): an aim along -z is no turn, one pitched up 10 degrees points
    /// the barrel up 10 degrees and the up the same way back, and a gun whose barrel is along +z in its
    /// own frame (the pistols' hardpoints face the other way) is turned half way round to it.
    #[test]
    fn a_gun_is_turned_onto_its_aim_without_roll() {
        let level = gun_turn(Vec3::NEG_Z, Vec3::NEG_Z, Vec3::Y);
        assert!(level.angle_between(Quat::IDENTITY) < 1e-5);
        let aim = Quat::from_rotation_x(10f32.to_radians()) * Vec3::NEG_Z;
        let up = gun_turn(aim, Vec3::NEG_Z, Vec3::Y);
        assert!((up * Vec3::NEG_Z - aim).length() < 1e-5);
        assert!((up * Vec3::Y).x.abs() < 1e-5, "no roll");
        assert!((up * Vec3::Y).y > 0.98);
        let back = gun_turn(Vec3::NEG_Z, Vec3::Z, Vec3::Y);
        assert!((back * Vec3::Z - Vec3::NEG_Z).length() < 1e-5);
        assert!((back * Vec3::Y - Vec3::Y).length() < 1e-5);
        // (an aim sideways turns the barrel there with the up still up)
        let side = gun_turn(Vec3::X, Vec3::NEG_Z, Vec3::Y);
        assert!((side * Vec3::NEG_Z - Vec3::X).length() < 1e-5);
        assert!((side * Vec3::Y - Vec3::Y).length() < 1e-5);
    }

    /// The arms' triangles: a triangle stays when all three of its vertices have at least ARMS_SHARE of
    /// their skin weight on the arm bones; one with a vertex on the torso goes.
    #[test]
    fn the_arms_keep_the_triangles_skinned_to_them() {
        // bones: 0 torso, 1 forearm, 2 hand (the arm: 1 and 2)
        let arm = [false, true, true];
        // vertices 0-2 on the forearm and the hand (0.6 + 0.4 and 1.0), 3 on the torso, 4 half and half
        let joints = [[1, 2, 0, 0], [2, 0, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0], [1, 0, 0, 0]];
        let weights = [[0.6, 0.4, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.5, 0.5, 0.0, 0.0]];
        // triangles (0 1 2) and (2 3 4) and (0 2 4)
        let indices = [0, 1, 2, 2, 3, 4, 0, 2, 4];
        let kept = arms::arm_triangles(&indices, &joints, &weights, &arm);
        // (the second has the torso's vertex 3; the third's vertex 4 has exactly half on the arm: kept)
        assert_eq!(kept, vec![0, 1, 2, 0, 2, 4]);
    }

    /// The hooks' times: `<s>,<s>...` read in order, what isn't a number left out.
    #[test]
    fn hook_times_are_read() {
        std::env::set_var("BF_FP_TEST_TIMES", "1.5, 3,x,4.25");
        assert_eq!(times("BF_FP_TEST_TIMES"), vec![1.5, 3.0, 4.25]);
        std::env::remove_var("BF_FP_TEST_TIMES");
        assert!(times("BF_FP_TEST_TIMES_NONE").is_empty());
    }
}
