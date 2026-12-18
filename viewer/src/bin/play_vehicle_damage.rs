//! Vehicles: a damaged hummer shows it (#663, under the vehicles epic #552): light smoke from its bonnet at half its hit points, black
//! smoke and bursts of sparks at a quarter, a fire at a tenth, each with its sound, and the engine of a ridden one misfiring. The
//! hummer's bar in the ride's HUD flashes on every hit and blinks red at a quarter (play_vehicle_hud.rs, the game's bar widget's rules).
//!
//! **What the real game does: nothing like it.** No object shows its damage before it dies: take-damage (FUN_002232d0) posts
//! CBT_DAMAGED and lowers the hit points, a game object's handler (FUN_00156e50) answers CBT_DAMAGED with the trigger event
//! DAMAGED (FUN_001fe3d0), its push and the cash, and a turret's (0x22a450) hands it the same way; nothing on the path reads the share
//! of hit points left. The game's only health-share steps are a character's brain's (EVT_HEALTH_PCT_75/50/25, 0x116180) and the
//! squad's EVT_HEALTH_LOW at 50 (FUN_0001ab90). The hummer's type (`fv_hummer`, 100 hit points) has empty attached-effect slots and
//! an empty debris list, no damaged mesh or texture, and no engine or exhaust point (its four hardpoints are a row across the rear
//! bed); the data has no sputter, alarm or warning sound (#663's leads).
//!
//! **What is the demo's own, and so invented** (the product owner's stages of 2026-12-10, and sparks of 2026-12-11): the stages, their
//! thresholds and pairings, the bonnet's point, the intervals and the misfire. **Every effect and sound is the game's own**: the effects
//! are common's library's, the sounds the levels' libraries'.
//!  - **The stages** (`Stage::of`): the share is the hummer's hit points (`Scenery::hit_points`: the shots, the blasts, the crashes and the
//!    hooks all go through the object's own damage) over its full (`Hummer::full`), the full being its type's hit points or what it had
//!    when the map started, whichever is more: the ride HUD's rule (`RideHud::full`, play_vehicle_hud.rs), 100 on every map. The two are
//!    taken at different times, `Hummer::full` at the map's first frame and `RideHud::full` as the ride starts, so they can differ only
//!    under BF_SCENERY_HP, for a hummer given more than its type's 100 and hit before the ride: the stages then go by its full at the
//!    map's start and the bar by its full at the ride's, and the bar's red blink need not come with the black smoke. A stage starts when
//!    the share is **at or under** its threshold, as the bar widget's blink does (FUN_000b76c0): `LIGHT_SMOKE_AT` 0.5, `BLACK_SMOKE_AT`
//!    0.25 (the widget's own threshold, FUN_000b6cc0's +0x68), `FIRE_AT` 0.10, all **invented**. The cues are the hummer object's: a
//!    parked hummer that has been shot smokes too.
//!     - stage 1, **light smoke**: `smoke_light` (h_1833ec64: a thin pale plume, cards 0.5 to 1.6 m, about 6 a second, life 8.5-13 s);
//!       the engine of a ridden one misfires now and then (`MISFIRE_GAP_LIGHT`).
//!     - stage 2, **black smoke and sparks**: `breakup_autocan_smoke` (h_e2f46e7b: a dark column, cards 1.05 to 3.71 m, the human
//!       turret's wreck slot's, which the game never starts as it is `is-static`, FUN_0015b000) in place of the light smoke; a burst of
//!       **`wmat_metal2`'s orange sparks** (h_0a036f4d, the spark half of a metal hit: the product owner's choice over `breakup_autocan`'s
//!       blue arcs, 2026-12-11) every `BURST_GAP` at a random point of the bonnet's top or the grille (`burst_point`), each with **the
//!       zap** h_0a631667 (the game's console and big lamppost breakups play it) at the point; the engine misfires more often
//!       (`MISFIRE_GAP_HEAVY`).
//!     - stage 3, **fire**: `trashfire_outside` (h_edc1ab42: the outdoor trash fires' flames, ANIMFIRE) and its light `light_campfire`
//!       (h_fe12ab97) under the black smoke, and **the fire loop** `obj_casp_chopperburn` (h_f5c6b0a2: e01's downed chopper's burn, 2.35 s,
//!       falloff 10 / 50 m: far enough to be heard from the ride's chase view, which the trash fire's own loop h_1bd97595, 3 / 10 m, is not).
//!     - at death, #559's blast, wreck and burn (play_vehicle_wreck.rs): **the stage effects die down** (no new particles: those out live
//!       their lives, as a hardpoint effect's going does, #308) **and the fire loop stops**, the frame the hummer dies, a frame before the
//!       swap. A hummer broken, or taken away by a destroyer trigger (`Arena::set_gone`), does the same. **The map editor's deletion
//!       doesn't**: it parks the hummer `PARK_DEPTH` (1000 m) under its place and hides it (play_editor_select.rs `delete`, `move_level`)
//!       without taking it away, and `cue` follows its moved place (`Arena::moving_place`), so a deleted damaged hummer keeps its cues
//!       under the map until an undo brings it back or the map ends (Not done, below).
//!  - **Where on the hummer** (`BONNET`): the middle of the top of the bonnet's geoset, in the hummer's own frame, its front -z
//!    (`BF_PART_DUMP=f624d98a` on sdm_e10). The stage effects stand there upright, turned to the hummer's heading (`heading`), and follow
//!    it each frame; their particles are the effects' own: the smoke's stay where they were born, so a moving hummer trails its smoke,
//!    and **the fire's and its light's ride on the effect** (`AleEffect::with_carried`, ale_fx.rs: the trash fire's emitter says its
//!    particles are not attached, h_e2999ffd false, which left in the world laid its 0.8-1.6 s flames 12-24 m behind a hummer at its top
//!    speed), so the fire stays on the bonnet.
//!  - **Under a liquid** (#650): while the bonnet's point is in a liquid (`Arena::liquid_inside`) a hummer's stage effects die down, no
//!    sparks burst and the fire loop stops; they start again when it comes out.
//!  - **The misfire** (`Misfire`, a "should" of the ticket): the data has no sputter, so the cue is #639's engine voice dipping
//!    (play_vehicle_sound.rs `hum` reads `Misfire`): at once to `MISFIRE_VOLUME` of its volume and `MISFIRE_OCTAVES` down, back over
//!    `MISFIRE_LENGTH`. Only while the player rides the hummer and its engine runs (not flooded, not in a quiet world). Every number
//!    is a guess for the product owner to judge by ear.
//!  - **The random** for the intervals, the points and the effects' seeds is the hummer's own (`Hummer::random`: the game's LCG step
//!    from the placement's name), not the shots' `GameRandom`: a hummer's cues move no shot's damage roll, effect seed or hit sound, and
//!    `BF_STATE_LOG`'s `rnd` stays what the shots make it (#639's precedent).
//!  - **Sounds borrowed** (`borrow`, at a hummer map's load, and with the first hummer the map editor puts down on a map without one,
//!    #662): the zap is in e16's and mp8's libraries, not the other hummer maps', so it is
//!    read from mp8 (5.5 MB, the cheapest) or e16; the fire loop is in e01's library alone, streamed, read from e01 with its language
//!    bank. Both go through `Game::load_sounds_from`, which notes them in `Game::borrowed_sounds`.
//!  - The sounds stop for a quiet world (a cutscene that has it, the map editor's edit mode, the player's death: the engine's rule,
//!    play_vehicle_sound.rs) and at the map's end, which takes every entity the map made (play.rs `end_play`). The effects and the
//!    sparks don't stop for a quiet world.
//!  - **A hummer the map editor puts down** (#662, play_placed_vehicles.rs; a level's copied and pasted is one) has its cues as a level's
//!    has: it joins the map's hummers the frame it is made (from the list of usables, past those known). Its deletion takes it away
//!    (`Arena::set_gone`: its cues stop as a destroyer trigger's taking does), unlike a level hummer's, which is parked.
//!  - **Not done**: a damaged level hummer the map editor deletes keeps its cues 1000 m under the map (its
//!    effects and bursts go on there, its zaps and fire loop out of earshot: past their 30 and 50 m) until an undo or the map's end,
//!    as the deletion parks it rather than taking it away (above); the stage effects are compiled when a hummer first reaches a stage,
//!    not warmed up at the map's start as #559's blast is (compiling them there would change an undamaged hummer's state log: #240).
//!
//! Where it runs: one system (`cue`) in the ride's schedule (`vehicles::VehicleUpdate`), after the wreck's (`vehicle_wreck::wreck`) and
//! the view (play_vehicle_camera.rs `place_view`: the hummer has been driven this frame, and the listener is the ride's eye) and before
//! the engine's sound (play_vehicle_sound.rs `hum`, which reads the misfire's dip). No system is added to `Update`.
//!
//! Test hooks: BF_TEST_VEHICLE_DAMAGE (play_vehicle_wreck.rs) deals a hummer its damage at set times; BF_VEHICLE_LOG logs each stage a
//! hummer reaches (its hit points, the effects started at the bonnet's point and those that die down), each burst, a liquid over the
//! bonnet and the die-down at its death; BF_SOUND_LOG the borrowed sounds and where they came from, each zap, the fire loop's start, its
//! volume about every `LOG_EVERY` s and its stop, and each misfire.

use std::time::Instant;

use super::scenery::Scenery;
use super::vehicles::{self, VehicleControl, VehicleUpdate, HUMMER};
use super::*;
use bf_viewer::ale_fx::{AleAssets, AleEffect};

/// The share of its full hit points at or under which a hummer smokes lightly (stage 1): **invented** (the product owner's stages,
/// 2026-12-10), after the game's 50 steps for characters (a brain's EVT_HEALTH_PCT_50, 0x116180; the squad's EVT_HEALTH_LOW at 50,
/// FUN_0001ab90).
const LIGHT_SMOKE_AT: f32 = 0.5;
/// The share at or under which it smokes black and sparks (stage 2): **invented**, the bar widget's own low threshold (FUN_000b6cc0's
/// +0x68, 0.25: `hud::LOW_HEALTH`), so the black smoke comes with the bar's red blink.
const BLACK_SMOKE_AT: f32 = 0.25;
/// The share at or under which it burns (stage 3): **invented**, the product owner's example.
const FIRE_AT: f32 = 0.10;

/// How damaged a hummer looks (see the module notes), by the share of its hit points left (`of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    /// over half: nothing
    Whole,
    /// stage 1: light smoke, misfires now and then
    Smoking,
    /// stage 2: black smoke, sparks and their zap, misfires more often
    Sparking,
    /// stage 3: the black smoke, a fire and its loop
    Burning,
}

impl Stage {
    /// The stage of a hummer with `hp` of its `full` hit points: the last whose threshold the share is at or under.
    fn of(hp: f32, full: f32) -> Stage {
        if hp <= FIRE_AT * full {
            Stage::Burning
        } else if hp <= BLACK_SMOKE_AT * full {
            Stage::Sparking
        } else if hp <= LIGHT_SMOKE_AT * full {
            Stage::Smoking
        } else {
            Stage::Whole
        }
    }

    /// Its number and what it shows, for the log.
    fn said(self) -> &'static str {
        match self {
            Stage::Whole => "0 (whole)",
            Stage::Smoking => "1 (light smoke)",
            Stage::Sparking => "2 (black smoke and sparks)",
            Stage::Burning => "3 (fire)",
        }
    }

    /// The effects it shows at the bonnet's point (see the module notes).
    fn looks(self) -> &'static [Look] {
        match self {
            Stage::Whole => &[],
            Stage::Smoking => &[LIGHT_SMOKE],
            Stage::Sparking => &[BLACK_SMOKE],
            Stage::Burning => &[BLACK_SMOKE, FIRE, FIRE_LIGHT],
        }
    }

    /// Whether sparks burst from it (stage 2 on).
    fn bursts(self) -> bool {
        self >= Stage::Sparking
    }

    /// How often the ridden hummer's engine misfires (s, the least and the most between two), from stage 1 on.
    fn misfire_gap(self) -> Option<(f32, f32)> {
        match self {
            Stage::Whole => None,
            Stage::Smoking => Some(MISFIRE_GAP_LIGHT),
            Stage::Sparking | Stage::Burning => Some(MISFIRE_GAP_HEAVY),
        }
    }
}

/// One effect of a stage's look: its ALE effect (common's library, by its name's hash), its name for the log, and whether its particles
/// ride on it (`AleEffect::with_carried`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Look {
    effect: u32,
    name: &'static str,
    carried: bool,
}

/// Stage 1's smoke: `smoke_light` (h_1833ec64, tools/ale_tool.py: its emitter `smoke_Cone.emt#1.emt`, a cone of radius 0-0.15 m and
/// spread 0-4.9 degrees, 5.9-6.5 a second, life 8.5-13 s, rising at 0.6-0.85 m/s; its cards `smokecard.tga` grey 0.33 to 0.76, alpha
/// up to 0.42, 0.51 to 1.63 m). No object type names it. Its particles stay in the world (no h_e2999ffd): a moving hummer trails it.
const LIGHT_SMOKE: Look = Look { effect: 0x1833_EC64, name: "smoke_light", carried: false };
/// Stage 2's and 3's smoke: `breakup_autocan_smoke` (h_e2f46e7b: a cone 0.47 m under its centre, radius 0.60-1.48 m, spread 0-14.9
/// degrees, 4.5-5.6 a second, life 2.6-6.3 s, rising at 1.5-2.1 m/s; its cards grey 0.45 darkening to 0.11, alpha 0.5, 1.05 to 3.71 m,
/// in the wind field `shipwreck_wind_sml.fld`). The human turret's wreck's attached effect, never started by the game (`is-static`).
const BLACK_SMOKE: Look = Look { effect: 0xE2F4_6E7B, name: "breakup_autocan_smoke", carried: false };
/// Stage 3's flames: `trashfire_outside` (h_edc1ab42: a 0.41 x 0.11 x 0.35 m box, about 30 flames a second, life 0.8-1.6 s, ANIMFIRE
/// cards 0.57 to 2.87 m), the outdoor trash fires' (type h_eeeb69e3). Carried: its emitter's h_e2999ffd is false, and the fire is to
/// stay on the bonnet.
const FIRE: Look = Look { effect: 0xEDC1_AB42, name: "trashfire_outside", carried: true };
/// Stage 3's light: `light_campfire` (h_fe12ab97: a lamp 1.58 m over the effect, reach 6.4-7.2 m, gold to orange), the trash fire h_0d0294a4's
/// and e01's campfires' light. Carried with the flames.
const FIRE_LIGHT: Look = Look { effect: 0xFE12_AB97, name: "light_campfire", carried: true };
/// Stage 2's bursts: `wmat_metal2` (h_0a036f4d: its emitter `wmat_metal_sprk2.emt`, an FxCubeEmitter of 0.1 s throwing some 27 sparks
/// up to 67.7 degrees off its +y at 4.8 m/s, life 0.5-0.7 s; `spark.tga` added, white-gold to orange), the spark half of a metal
/// hit. **The product owner's choice** (2026-12-11), over `breakup_autocan`'s blue arcs, from a capture of both.
const SPARKS: u32 = 0x0A03_6F4D;
/// The user parameter the stage effects and the sparks run at: 1, **the demo's own choice** (invented, as the docs' list says: the game
/// never starts these effects at a damaged hummer, so it gives them no user parameter there). 1 is the effect types' own on 5501 of the
/// data's 5645 (h_0c88c46c; #559's blast and burn too), and a metal hit's at a kill (FUN_0022cd80: `hit_sp`, play.rs), its strongest.
const STAGE_USER: f32 = 1.0;

/// The zap with each burst: h_0a631667 (0.48 s; its entry's falloff 5, max distance 30, in memory), in the libraries of e05, e16, e40,
/// m01_a, mp8 and sdm_e34, of the hummer maps only e16's and mp8's. The game plays it at the console's breakup (h_e8142f0d) and the big
/// lamppost's (h_19d4ad75).
pub(super) const ZAP: u32 = 0x0A63_1667;
/// The fire's loop: `obj_casp_chopperburn` (h_f5c6b0a2: 2.35 s; its entry's falloff 10, max distance 50, no volume given: 1), streamed,
/// in e01's library alone, where a looping sound-trigger (h_1268aada) plays it at the downed chopper out to 40 m.
pub(super) const FIRE_LOOP: u32 = 0xF5C6_B0A2;
/// The levels the zap is read from where the map's libraries lack it, in the order they're tried, by what a read costs (the archive
/// plus the language bank): mp8 5.5 MB (5.4 + 0.05), e16 16.3 (9.5 + 6.8).
const ZAP_DONORS: [&str; 2] = ["mp8", "e16"];
/// The level the fire loop is read from: e01, the only one that has it (10.5 MB + its language bank's 9.0).
const FIRE_LOOP_DONORS: [&str; 1] = ["e01"];
/// The language of the streamed banks (`load_map`'s).
const LANG: &str = "en";
/// The kind of sound request the zap is given (`WorldSound::kind`): none, as #639's knocks (play_vehicle_sound.rs `KIND_NONE`).
const KIND_NONE: u8 = 0;

/// The bonnet's point, in the hummer's own frame (its front -z): the middle of the top of the bonnet's geoset h_05b6c828 (x -1.34 to
/// 1.34, y 1.00 to 1.62, z -2.55 to -1.25: `BF_PART_DUMP=f624d98a` on sdm_e10). The smoke and the fire start here. **The demo's own**:
/// the data has no engine point.
const BONNET: Vec3 = Vec3::new(0.0, 1.62, -1.90);
/// Where on the bonnet's top a burst may come from (the hummer's frame, at `BONNET`'s height): the geoset's span, 0.1-0.15 m in from
/// its edges. **The demo's own.**
const BONNET_TOP_X: (f32, f32) = (-1.2, 1.2);
const BONNET_TOP_Z: (f32, f32) = (-2.45, -1.35);
/// Where on the grille a burst may come from: its geoset h_fdefe372's face (x -1.16 to 1.15, y 1.31 to 1.61, its front at z -2.71),
/// a little in from its edges, the sparks thrown forward. **The demo's own.**
const GRILLE_X: (f32, f32) = (-1.1, 1.1);
const GRILLE_Y: (f32, f32) = (1.33, 1.59);
const GRILLE_Z: f32 = -2.71;

/// The time between two bursts of sparks (s, the least and the most): **invented**, the ticket's 1.5-4 s.
const BURST_GAP: (f32, f32) = (1.5, 4.0);
/// The time between two misfires of a ridden hummer's engine at stage 1 (s): **invented**, the ticket's 4-8 s.
const MISFIRE_GAP_LIGHT: (f32, f32) = (4.0, 8.0);
/// The same from stage 2 (s): **invented**, the ticket's 1-3 s.
const MISFIRE_GAP_HEAVY: (f32, f32) = (1.0, 3.0);
/// How long a misfire's dip lasts (s): **invented**, the ticket's 0.1-0.3 s.
const MISFIRE_LENGTH: (f32, f32) = (0.1, 0.3);
/// The engine's volume at the bottom of a misfire, a share of what it would be: **invented**, to judge by ear (about -10 dB).
const MISFIRE_VOLUME: f32 = 0.3;
/// How far its pitch drops at the bottom of a misfire (octaves): **invented**, to judge by ear.
const MISFIRE_OCTAVES: f32 = 0.25;
/// The fire loop's fade-in and fade-out (s): **invented**, the engine's fade-out (play_vehicle_sound.rs `FADE_OUT`) both ways.
const LOOP_FADE_IN: f32 = 0.3;
const LOOP_FADE_OUT: f32 = 0.3;
/// BF_SOUND_LOG's fire loop line comes this often (s of the game's clock), as the engine's (play_vehicle_sound.rs `LOG_EVERY`).
const LOG_EVERY: f32 = 0.5;

/// The ridden hummer's engine's misfire this frame (see the module notes): which hummer's engine (its level object) and the dip, a share
/// of its volume and octaves of pitch (play_vehicle_sound.rs `hum` applies them). No dip: volume 1, 0 octaves.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct Misfire {
    pub object: Option<u32>,
    pub volume: f32,
    pub octaves: f32,
}

impl Default for Misfire {
    fn default() -> Self {
        Misfire { object: None, volume: 1.0, octaves: 0.0 }
    }
}

impl Misfire {
    /// The dip on the engine of the hummer of level object `object`: (a share of its volume, octaves of pitch).
    pub fn on(&self, object: u32) -> (f32, f32) {
        if self.object == Some(object) { (self.volume, self.octaves) } else { (1.0, 0.0) }
    }
}

/// A misfire under way: the time left and its whole length (s).
#[derive(Clone, Copy, Debug)]
struct Dip {
    left: f32,
    length: f32,
}

/// A burning hummer's fire loop: its looping voice (none under BF_MUTE), how long it has played (the fade-in), its own volume now and
/// when it was last logged (sim time).
struct FireLoop {
    voice: Option<Entity>,
    age: f32,
    own: f32,
    logged: f32,
}

/// A fire loop stopped, fading out: its voice, its own volume when it stopped and the time left (s).
struct Fading {
    voice: Option<Entity>,
    own: f32,
    left: f32,
}

/// One hummer of the map and its cues (see the module notes).
struct Hummer {
    /// its arena object (its place in `Level::objects`; past them for one the map editor put down, #662), its placement's name and its
    /// breakable's number
    object: u32,
    name: u32,
    breakable: usize,
    /// where it was placed (its level placement's transform, or where the map editor put it): where its cues are while it hasn't moved
    rest: Mat4,
    /// its full hit points: its type's or what it had at the map's first frame, the more
    full: f32,
    /// the stage it shows
    stage: Stage,
    /// the stage effects running at its bonnet: each look and its effect's entity
    running: Vec<(Look, Entity)>,
    /// the time to the next burst of sparks and to the next misfire (s), and the misfire under way
    burst_in: f32,
    misfire_in: f32,
    dip: Option<Dip>,
    /// its fire loop while it plays
    fire: Option<FireLoop>,
    /// its own random state (see the module notes): the game's LCG step from its placement's name, a value of the shots' type that is
    /// not the shots' resource
    random: GameRandom,
    /// dead, broken or taken away: its cues are over
    over: bool,
    /// the bonnet's point was under a liquid's surface at the last look
    drowned: bool,
}

impl Hummer {
    /// A hummer of arena object `object`, its placement named `name`, breakable `breakable`, placed at `rest`, of `full` hit points: whole,
    /// nothing running.
    fn new(object: u32, name: u32, breakable: usize, rest: Mat4, full: f32) -> Hummer {
        Hummer { object, name, breakable, rest, full, stage: Stage::Whole, running: vec![], burst_in: 0.0, misfire_in: 0.0, dip: None, fire: None,
                 random: GameRandom(name), over: false, drowned: false }
    }
}

/// This map's hummers and the fire loops fading out. A component of an entity of its own, which the first `cue` of a map spawns, so that
/// it goes with the map (play.rs `end_play` despawns what a map made, the effects and the voices too) and the next map starts with a
/// new one, as #559's `Wrecks` does (a system in `OnEnter(Playing)` would reorder that schedule's other systems).
#[derive(Component, Default)]
struct Damages {
    /// the map's hummers with hit points, found once its arena and the scenery's list are up, and those the map editor puts down after
    /// (#662)
    hummers: Option<Vec<Hummer>>,
    fading: Vec<Fading>,
}

/// Marks a stage effect's entity (the smoke, the fire and its light at a hummer's bonnet), which `cue` puts where the bonnet is each frame.
#[derive(Component)]
struct StageEffect;

/// Marks a fire loop's voice entity.
#[derive(Component)]
struct FireVoice;

/// The cues' system, in the ride's schedule (see the module notes), and the misfire's resource. Its three orderings need none of the
/// others' commands applied (the wreck's death is the arena's, the view's listener a static, the dip a resource written in place), so
/// they add no sync point (`*_ignore_deferred`, as `flood`'s after `hum`).
pub fn plugin(app: &mut App) {
    app.init_resource::<Misfire>().add_systems(
        VehicleUpdate,
        cue.after_ignore_deferred(super::vehicle_wreck::wreck).after_ignore_deferred(super::vehicle_camera::place_view)
            .before_ignore_deferred(super::vehicle_sound::hum).run_if(in_state(AppState::Playing)),
    );
}

/// Reads into `game` the sounds the stages need that the map's libraries lack (`Game::load_sounds_from`: what the map's own libraries
/// have is left alone): the zap from mp8 or e16 (`ZAP_DONORS`), the fire loop from e01 (`FIRE_LOOP_DONORS`). Called at a hummer map's
/// load, on the load's thread, beside #639's (play.rs `load_map`), and with the first hummer the map editor puts down on a map that has
/// none (#662, play_placed_vehicles.rs `borrow_sounds`). Returns what it found and where from; BF_SOUND_LOG says so, and how long the
/// reads took.
pub fn borrow(game: &mut Game) -> Vec<(u32, String)> {
    let t = Instant::now();
    let mut found = game.load_sounds_from(&data_dir(), &ZAP_DONORS, LANG, &[ZAP]);
    found.extend(game.load_sounds_from(&data_dir(), &FIRE_LOOP_DONORS, LANG, &[FIRE_LOOP]));
    if std::env::var("BF_SOUND_LOG").is_ok() {
        let what = |id: u32| if id == ZAP { "zap" } else { "fire loop" };
        for (id, from) in &found {
            println!("sound {id:08x}: the damaged hummer's {} read from {from}'s libraries (the map's own lack it)", what(*id));
        }
        for id in [ZAP, FIRE_LOOP] {
            if !game.sounds.has(id) {
                println!("sound {id:08x}: the damaged hummer's {} is in no library tried: none plays", what(id));
            }
        }
        println!("the damaged hummer's sounds: {} read in {:.0} ms", found.len(), t.elapsed().as_secs_f32() * 1000.0);
    }
    found
}

/// A time drawn from the hummer's own random between the least and the most of `range`.
fn between(random: &mut GameRandom, (lo, hi): (f32, f32)) -> f32 {
    lo + (hi - lo) * random.unit()
}

/// Where a burst of sparks comes from (the hummer's frame), drawn from the hummer's own random: a point of the bonnet's top or of the
/// grille, the one or the other by their areas (so any point of the two is as likely), with the way the sparks are thrown (up off the
/// bonnet, forward off the grille) and its name for the log.
fn burst_point(random: &mut GameRandom) -> (Vec3, Vec3, &'static str) {
    let top = (BONNET_TOP_X.1 - BONNET_TOP_X.0) * (BONNET_TOP_Z.1 - BONNET_TOP_Z.0);
    let grille = (GRILLE_X.1 - GRILLE_X.0) * (GRILLE_Y.1 - GRILLE_Y.0);
    if random.unit() * (top + grille) < top {
        let (x, z) = (between(random, BONNET_TOP_X), between(random, BONNET_TOP_Z));
        (Vec3::new(x, BONNET.y, z), Vec3::Y, "the bonnet's top")
    } else {
        let (x, y) = (between(random, GRILLE_X), between(random, GRILLE_Y));
        (Vec3::new(x, y, GRILLE_Z), Vec3::NEG_Z, "the grille")
    }
}

/// The misfire's dip `left` s before its end of `length`: (a share of the engine's volume, octaves of pitch), at once the deepest
/// (`MISFIRE_VOLUME`, `MISFIRE_OCTAVES` down), back to none in a straight line by its end. **Invented.**
fn dip_at(left: f32, length: f32) -> (f32, f32) {
    let k = (left / length.max(1e-3)).clamp(0.0, 1.0);
    (1.0 - (1.0 - MISFIRE_VOLUME) * k, -MISFIRE_OCTAVES * k)
}

/// A hummer at `pose` turned to its heading alone (about the world's vertical): the stage effects stand upright on it, their smoke rising
/// whatever the hummer's tilt.
fn heading(pose: Mat4) -> Quat {
    let z = pose.transform_vector3(Vec3::Z);
    Quat::from_rotation_y(z.x.atan2(z.z))
}

/// The stage effects `running` die down (see the module notes): each made inactive (`AleEffect::active`: no new particles) and taken
/// away once its particles have lived out their lives (`AleExpire`, the effect's `Compiled::duration`); one not made yet is taken
/// away at once. Returns their names.
fn die_down(commands: &mut Commands, effects: &mut Query<(&mut AleEffect, &mut Transform, &mut GlobalTransform), With<StageEffect>>,
            running: Vec<(Look, Entity)>) -> Vec<&'static str> {
    running.into_iter().map(|(look, e)| {
        match effects.get_mut(e) {
            Ok((mut fx, _, _)) => {
                fx.active = false;
                let life = fx.fx.duration();
                commands.entity(e).insert(AleExpire(life));
            }
            Err(_) => commands.entity(e).try_despawn(),
        }
        look.name
    }).collect()
}

/// A squad deathmatch's next round (#800, play_round_hummers.rs puts the map's hummers back, repaired): every hummer's cues end at
/// once, with nothing left to die down under the cut to black (every stage effect, running or dying down, taken away with its
/// particles, `ale_fx::TakenAway`; the fire loops' voices, those fading too, stopped), the misfire with them, and the hummers are found
/// again by the next `cue` from their mended hit points, as at the map's first frame. Reloaded's own: the game's hummer shows no damage
/// (see the module notes). A burst's sparks, a moment's effect, are left to end by themselves.
pub(super) fn round_reset(world: &mut World) {
    let mut voices = vec![];
    for mut d in world.query::<&mut Damages>().iter_mut(world) {
        let Damages { hummers, fading } = &mut *d;
        for hum in hummers.take().into_iter().flatten() {
            voices.extend(hum.fire.and_then(|f| f.voice));
        }
        voices.extend(fading.drain(..).filter_map(|f| f.voice));
    }
    let effects: Vec<Entity> = world.query_filtered::<Entity, With<StageEffect>>().iter(world).collect();
    for e in effects {
        if let Ok(mut fx) = world.get_entity_mut(e) {
            fx.insert(bf_viewer::ale_fx::TakenAway);
        }
    }
    for e in voices {
        let _ = world.try_despawn(e);
    }
    world.insert_resource(Misfire::default());
}

/// A fire loop stops (`why` for the log): its voice fades out over `LOOP_FADE_OUT`.
fn stop_loop(fading: &mut Vec<Fading>, fire: FireLoop, now: f32, log: bool, name: &str, why: &str) {
    if log {
        println!("t={now:6.2} sound {FIRE_LOOP:08x} stops (the fire loop of {name}, {why}; fading out over {LOOP_FADE_OUT} s)");
    }
    fading.push(Fading { voice: fire.voice, own: fire.own, left: LOOP_FADE_OUT });
}

/// Each hummer's cues this frame (see the module notes): the map's hummers found at its first frame; for each one still standing, its
/// stage from its hit points (logged as it changes); its stage effects started, died down and put at its bonnet; its sparks and their
/// zap; the misfires of the ridden one's engine (`Misfire`); its fire loop started, set by the distance from the listener and stopped;
/// and for one that has died (or broken, or been taken away) everything died down and stopped, once.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn cue(mut commands: Commands, mut states: Query<&mut Damages>, scenery: Res<Scenery>, mut game: ResMut<GameData>, map: Res<MapLevel>,
       time: Res<Time>, mut player: ResMut<Player>, (ctl, usables): (Res<VehicleControl>, Option<Res<super::usables::Usables>>),
       mode: Res<State<editor::EditorMode>>,
       (mut ale, mut images, mut materials): (Option<ResMut<AleAssets>>, ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
       (mut cache, mut sources): (ResMut<SoundCache>, ResMut<Assets<AudioSource>>), mut misfire: ResMut<Misfire>,
       mut effects: Query<(&mut AleEffect, &mut Transform, &mut GlobalTransform), With<StageEffect>>,
       mut voices: Query<&mut sound_classes::Voice, With<FireVoice>>) {
    // (the map's state: made at its first frame, the commands applied before the next; until the hummers are found, no dip is left
    // from the map before, which the map's end doesn't take: it is a resource)
    let Ok(mut damages) = states.single_mut() else {
        commands.spawn((Damages::default(), Name::new("hummer damage")));
        misfire.set_if_neq(Misfire::default());
        return;
    };
    let Some(arena) = world::arena() else {
        misfire.set_if_neq(Misfire::default());
        return;
    };
    if !scenery.is_ready() {
        misfire.set_if_neq(Misfire::default());
        return;
    }
    let (vlog, slog, mute) = (std::env::var("BF_VEHICLE_LOG").is_ok(), std::env::var("BF_SOUND_LOG").is_ok(), std::env::var("BF_MUTE").is_ok());
    let dt = frame_dt(&time);
    let now = player.sim_time;
    let Damages { hummers, fading } = &mut *damages;
    let ty = game.0.shootable(HUMMER).map_or(0.0, |t| t.hitpoints);
    if hummers.is_none() {
        let found: Vec<Hummer> = map.0.as_ref().map_or(vec![], |level| level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER)
            .filter_map(|(i, o)| arena.breakable(i).map(|b| Hummer::new(i as u32, o.name, b, o.transform, ty.max(scenery.hit_points(b).unwrap_or(0.0))))).collect());
        if vlog && map.0.is_some() {
            println!("hummer damage: {} hummers with hit points on this map (light smoke at or under {LIGHT_SMOKE_AT}, black smoke and sparks at {BLACK_SMOKE_AT}, fire at {FIRE_AT} of their full)",
                     found.len());
        }
        *hummers = Some(found);
    }
    // (those the map editor has put down since, #662: the map's usable hummers past those known, each with hit points)
    if let (Some(known), Some(u)) = (hummers.as_mut(), usables.as_deref()) {
        let new: Vec<Hummer> = u.vehicles().filter(|v| !known.iter().any(|k| k.object == v.object as u32))
            .filter_map(|v| arena.breakable(v.object).map(|b| Hummer::new(v.object as u32, v.name, b, v.rest, ty.max(scenery.hit_points(b).unwrap_or(0.0))))).collect();
        for hum in new {
            if vlog {
                println!("t {:.2}: hummer damage: {} (object {}), put down by the map editor, is one of the map's hummers", player.sim_time,
                         vehicles::name_of(hum.name), hum.object);
            }
            known.push(hum);
        }
    }
    // the fire loops stopped fade out as the clock runs
    for f in fading.iter_mut() {
        f.left -= dt;
        let own = f.own * (f.left / LOOP_FADE_OUT).clamp(0.0, 1.0);
        if let Some(voice) = f.voice {
            if let Ok(mut v) = voices.get_mut(voice) {
                v.own = own;
            }
            if f.left <= 0.0 {
                commands.entity(voice).try_despawn();
            }
        }
    }
    fading.retain(|f| f.left > 0.0);
    // (the engine's quiet world: a cutscene that has it, the editor's edit mode, the player's death; play_vehicle_sound.rs `hum`)
    let quiet = script::in_cutscene() || player.dead || *mode.get() == editor::EditorMode::Edit;
    // (heard where play.rs `play_sounds` hears the world from: the turret's view, the ride's eye, else the body's)
    let listener = turret_control::listener().or_else(vehicles::listener).unwrap_or(player.position + Vec3::Y * (GROUND + player.height.max(0.0)));
    let ridden = ctl.riding().map(|v| v.object as u32);
    let mut dip = Misfire::default();
    let Some(hummers) = hummers.as_mut() else { return };
    for hum in hummers.iter_mut().filter(|h| !h.over) {
        let b = hum.breakable;
        let name = vehicles::name_of(hum.name);
        // its death (or a break, or its going): everything dies down and stops, once
        if arena.is_dead(b) || arena.is_broken(b) || arena.is_gone(b) {
            hum.over = true;
            let why = if arena.is_gone(b) { "taken away" } else if arena.is_dead(b) { "destroyed" } else { "broken" };
            let gone = die_down(&mut commands, &mut effects, std::mem::take(&mut hum.running));
            if vlog && hum.stage != Stage::Whole {
                println!("t {now:.2}: {name} is {why} at stage {}: its stage effects die down ({}), its sparks and misfires stop", hum.stage.said(),
                         if gone.is_empty() { "none was running".to_string() } else { gone.join(", ") });
            }
            if let Some(f) = hum.fire.take() {
                stop_loop(fading, f, now, slog, &name, why);
            }
            hum.dip = None;
            continue;
        }
        let Some(hp) = scenery.hit_points(b) else { continue };
        let stage = Stage::of(hp, hum.full);
        let pose = arena.moving_place(hum.object).unwrap_or(hum.rest);
        let bonnet = pose.transform_point3(BONNET);
        let place = Transform::from_translation(bonnet).with_rotation(heading(pose));
        // (a liquid over the bonnet's point: #650)
        let drowned = stage != Stage::Whole && arena.liquid_inside(bonnet).is_some();
        let was = hum.stage;
        if stage != was {
            hum.stage = stage;
            // (the first burst as the sparks begin; the misfires' clock as their pace changes)
            if stage.bursts() && !was.bursts() {
                hum.burst_in = 0.0;
            }
            if stage.misfire_gap() != was.misfire_gap() {
                hum.misfire_in = stage.misfire_gap().map_or(0.0, |g| between(&mut hum.random, g));
                hum.dip = None;
            }
        }
        if drowned != hum.drowned && vlog {
            println!("t {now:.2}: {name}'s bonnet ({bonnet:.2}) is {} a liquid's surface: its stage effects {}", if drowned { "under" } else { "out of" },
                     if drowned { "die down, no sparks, no fire loop" } else { "start again" });
        }
        hum.drowned = drowned;
        // the effects: those the stage no longer shows die down, those it shows start at the bonnet's point, and all follow it
        let wanted: &[Look] = if drowned { &[] } else { stage.looks() };
        let (keep, off): (Vec<(Look, Entity)>, Vec<(Look, Entity)>) = std::mem::take(&mut hum.running).into_iter().partition(|(l, _)| wanted.contains(l));
        hum.running = keep;
        let gone = die_down(&mut commands, &mut effects, off);
        let mut started = vec![];
        let missing: Vec<Look> = wanted.iter().filter(|l| !hum.running.iter().any(|(r, _)| r == *l)).copied().collect();
        for look in &missing {
            let Some(ale) = ale.as_deref_mut() else { break };
            let Some(c) = ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, look.effect) else { continue };
            let run = AleEffect::new(c, STAGE_USER, hum.random.stirred());
            let run = if look.carried { run.with_carried() } else { run };
            let e = commands.spawn((place, Visibility::default(), run, StageEffect, Name::new(format!("{} on {name}", look.name)))).id();
            hum.running.push((*look, e));
            started.push(format!("{} (h_{:08x}{})", look.name, look.effect, if look.carried { ", its particles riding on it" } else { "" }));
        }
        for &(_, e) in &hum.running {
            if let Ok((_, mut at, mut global)) = effects.get_mut(e) {
                *at = place;
                *global = GlobalTransform::from(place);
            }
        }
        if vlog && (stage != was || !started.is_empty() || !gone.is_empty()) {
            let what = if started.is_empty() { String::new() } else {
                format!(": {} {} at the bonnet's point {bonnet:.2}", started.join(", "), if started.len() == 1 { "starts" } else { "start" })
            };
            let off = if gone.is_empty() { String::new() } else { format!("; {} {} down", gone.join(", "), if gone.len() == 1 { "dies" } else { "die" }) };
            println!("t {now:.2}: {name} (object {}) is at stage {}: {hp:.1} of {:.1} hit points ({:.2} of its full){what}{off}", hum.object, stage.said(),
                     hum.full, hp / hum.full.max(1e-3));
        }
        // the sparks: the first as stage 2 begins, then every `BURST_GAP`, each with the zap
        if stage.bursts() && !drowned {
            hum.burst_in -= dt;
            if hum.burst_in <= 0.0 {
                let (local, normal, part) = burst_point(&mut hum.random);
                let at = pose.transform_point3(local);
                let (_, turn, _) = pose.to_scale_rotation_translation();
                let rotation = turn * Quat::from_rotation_arc(Vec3::Y, normal);
                let seed = hum.random.stirred();
                if let Some(c) = ale.as_deref_mut().and_then(|a| a.load_recorded_facing(&mut game.0, &mut images, &mut materials, SPARKS)) {
                    let life = c.duration();
                    commands.spawn((Transform::from_translation(at).with_rotation(rotation), Visibility::default(), AleEffect::once(c, STAGE_USER, seed),
                                    AleExpire(life), Name::new(format!("sparks on {name}"))));
                }
                hum.burst_in = between(&mut hum.random, BURST_GAP);
                let have = game.0.sounds.has(ZAP);
                if have && !quiet {
                    player.world_sounds.push(WorldSound { id: ZAP, at: Some(at), volume: None, pitch: 0.0, kind: KIND_NONE, gait: 0.0 });
                }
                if vlog || slog {
                    let zap = match (have, quiet) {
                        (false, _) => "no zap: it is in no loaded library".to_string(),
                        (true, true) => "no zap: the world is quiet".to_string(),
                        (true, false) => format!("the zap {ZAP:08x}{}", match game.0.borrowed_sounds.iter().find(|s| s.0 == ZAP) {
                            Some((_, from)) => format!(" (read from {from}'s libraries)"),
                            None => String::new(),
                        }),
                    };
                    println!("t {now:.2}: {name}'s sparks (wmat_metal2, h_{SPARKS:08x}) burst from {part} at {at:.2}, with {zap}; the next in {:.2} s", hum.burst_in);
                }
            }
        }
        // the misfires of the ridden hummer's engine, while it runs (play_vehicle_sound.rs `hum`: the ride on, the world not quiet, not flooded)
        let engine = ridden == Some(hum.object) && !quiet && !super::vehicle_liquid::flooded(hum.object);
        match (stage.misfire_gap(), engine) {
            (Some(gap), true) => {
                if let Some(d) = hum.dip.as_mut() {
                    d.left -= dt;
                    if d.left <= 0.0 {
                        hum.dip = None;
                    }
                }
                hum.misfire_in -= dt;
                if hum.misfire_in <= 0.0 {
                    let length = between(&mut hum.random, MISFIRE_LENGTH);
                    hum.dip = Some(Dip { left: length, length });
                    hum.misfire_in = between(&mut hum.random, gap);
                    if slog {
                        println!("t={now:6.2} sound {:08x} the hummer's engine misfires ({name}, stage {}): {length:.2} s, down to {MISFIRE_VOLUME} of its volume and {MISFIRE_OCTAVES} oct at once, back by its end; the next in {:.2} s",
                                 0x1F93_6150u32, stage.said(), hum.misfire_in);
                    }
                }
                if let Some(d) = hum.dip {
                    let (volume, octaves) = dip_at(d.left, d.length);
                    dip = Misfire { object: Some(hum.object), volume, octaves };
                }
            }
            _ => hum.dip = None,
        }
        // the fire loop: while it burns, out of a liquid, in a world that isn't quiet
        let burning = stage == Stage::Burning && !drowned && !quiet;
        if burning && hum.fire.is_none() {
            let handle = cache.0.entry(FIRE_LOOP).or_insert_with(|| game.0.sounds.wav(FIRE_LOOP).map(|w| sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }))).clone();
            let class = sound_classes::voice_class(&game.0.sounds, FIRE_LOOP);
            let voice = handle.clone().filter(|_| !mute).map(|h| {
                commands.spawn((AudioPlayer::new(h), PlaybackSettings::LOOP, sound_classes::Voice::new(class, 0.0), FireVoice, Name::new(format!("fire loop of {name}")))).id()
            });
            if slog {
                println!("t={now:6.2} sound {FIRE_LOOP:08x} looping (the fire loop of {name}){}{} at {bonnet:.2}", match game.0.borrowed_sounds.iter().find(|s| s.0 == FIRE_LOOP) {
                    Some((_, from)) => format!(", read from {from}'s libraries"),
                    None => String::new(),
                }, if mute { ": BF_MUTE" } else if handle.is_none() { ": no sample data" } else { "" });
            }
            hum.fire = Some(FireLoop { voice, age: 0.0, own: 0.0, logged: f32::NEG_INFINITY });
        } else if !burning {
            if let Some(f) = hum.fire.take() {
                let why = if drowned { "its bonnet is under a liquid" } else if quiet { "the world is quiet" } else { "it no longer burns" };
                stop_loop(fading, f, now, slog, &name, why);
            }
        }
        if let Some(f) = hum.fire.as_mut() {
            if dt > 0.0 {
                f.age += dt;
            }
            let entry = game.0.sounds.params(FIRE_LOOP);
            let d = listener.distance(bonnet);
            let gain = super::vehicle_sound::heard_at(d, entry);
            f.own = entry.map_or(1.0, |p| p.volume) * gain * (f.age / LOOP_FADE_IN).min(1.0);
            if let Some(voice) = f.voice {
                if let Ok(mut v) = voices.get_mut(voice) {
                    v.own = f.own;
                }
            }
            if slog && now - f.logged >= LOG_EVERY {
                f.logged = now;
                println!("t={now:6.2} sound {FIRE_LOOP:08x} the fire loop of {name}: volume {:.2} (x {gain:.2} at {d:.1} m from the listener, fade {:.2}) [{}]", f.own,
                         (f.age / LOOP_FADE_IN).min(1.0), sound_classes::describe_now(sound_classes::voice_class(&game.0.sounds, FIRE_LOOP), f.own));
            }
        }
    }
    misfire.set_if_neq(dip);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::hash::h;

    /// The effects and sounds are the game's by their names: each constant is its name's hash.
    #[test]
    fn the_effects_are_the_games_by_name() {
        for (look, name) in [(LIGHT_SMOKE, "smoke_light"), (BLACK_SMOKE, "breakup_autocan_smoke"), (FIRE, "trashfire_outside"), (FIRE_LIGHT, "light_campfire")] {
            assert_eq!(look.effect, h(name), "{name}");
            assert_eq!(look.name, name);
        }
        assert_eq!(SPARKS, h("wmat_metal2"));
        assert_eq!(FIRE_LOOP, h("obj_casp_chopperburn"));
    }

    /// The stages by the share left, at or under each threshold: 51 whole, 50 smoking, 26 smoking, 25 sparking, 11 sparking, 10 and
    /// 0 burning; a hummer given 200 by BF_SCENERY_HP smokes at 100. Each stage's look, bursts and misfires.
    #[test]
    fn the_stages_start_at_or_under_their_thresholds() {
        let at = |hp: f32| Stage::of(hp, 100.0);
        assert_eq!(at(100.0), Stage::Whole);
        assert_eq!(at(51.0), Stage::Whole);
        assert_eq!(at(50.0), Stage::Smoking);
        assert_eq!(at(26.0), Stage::Smoking);
        assert_eq!(at(25.0), Stage::Sparking);
        assert_eq!(at(11.0), Stage::Sparking);
        assert_eq!(at(10.0), Stage::Burning);
        assert_eq!(at(0.0), Stage::Burning);
        assert_eq!(Stage::of(100.0, 200.0), Stage::Smoking);
        assert_eq!(Stage::Whole.looks(), &[] as &[Look]);
        assert_eq!(Stage::Smoking.looks(), &[LIGHT_SMOKE]);
        assert_eq!(Stage::Sparking.looks(), &[BLACK_SMOKE]);
        assert_eq!(Stage::Burning.looks(), &[BLACK_SMOKE, FIRE, FIRE_LIGHT]);
        assert!(!Stage::Smoking.bursts() && Stage::Sparking.bursts() && Stage::Burning.bursts());
        assert_eq!(Stage::Whole.misfire_gap(), None);
        assert_eq!(Stage::Smoking.misfire_gap(), Some((4.0, 8.0)));
        assert_eq!(Stage::Burning.misfire_gap(), Some((1.0, 3.0)));
        // (only the fire and its light ride on their effect)
        assert!(FIRE.carried && FIRE_LIGHT.carried && !LIGHT_SMOKE.carried && !BLACK_SMOKE.carried);
    }

    /// The hummer's own random: the same name gives the same draws (a run repeats), and the draws stay in their ranges; the bursts
    /// come from the bonnet's top and the grille, about as often as their areas say, on them.
    #[test]
    fn the_draws_are_the_hummers_own_and_in_range() {
        let (mut a, mut b) = (GameRandom(h("fv_hummer_0")), GameRandom(h("fv_hummer_0")));
        for _ in 0..100 {
            let x = between(&mut a, BURST_GAP);
            assert_eq!(x, between(&mut b, BURST_GAP));
            assert!((1.5..=4.0).contains(&x), "{x}");
        }
        let mut r = GameRandom(h("fv_hummer_1"));
        let (mut tops, n) = (0, 2000);
        for _ in 0..n {
            let (p, normal, _) = burst_point(&mut r);
            if normal == Vec3::Y {
                tops += 1;
                assert!(p.y == BONNET.y && (-1.2..=1.2).contains(&p.x) && (-2.45..=-1.35).contains(&p.z), "{p}");
            } else {
                assert_eq!(normal, Vec3::NEG_Z);
                assert!(p.z == GRILLE_Z && (-1.1..=1.1).contains(&p.x) && (1.33..=1.59).contains(&p.y), "{p}");
            }
        }
        // (the top's 2.64 m^2 against the grille's 0.572: 0.82 of them)
        let share = tops as f32 / n as f32;
        assert!((share - 0.822).abs() < 0.04, "{share}");
    }

    /// The misfire's dip: the deepest at its start, none at its end, halfway between at its middle.
    #[test]
    fn a_misfire_dips_at_once_and_comes_back() {
        assert_eq!(dip_at(0.2, 0.2), (MISFIRE_VOLUME, -MISFIRE_OCTAVES));
        assert_eq!(dip_at(0.0, 0.2), (1.0, 0.0));
        let (v, o) = dip_at(0.1, 0.2);
        assert!((v - (1.0 + MISFIRE_VOLUME) * 0.5).abs() < 1e-6 && (o + MISFIRE_OCTAVES * 0.5).abs() < 1e-6, "{v} {o}");
        // (a dip is only for the hummer it was made for)
        let m = Misfire { object: Some(7), volume: 0.5, octaves: -0.1 };
        assert_eq!(m.on(7), (0.5, -0.1));
        assert_eq!(m.on(8), (1.0, 0.0));
        assert_eq!(Misfire::default().on(7), (1.0, 0.0));
    }

    /// The effects stand upright, turned to the hummer's heading: a hummer turned 90 degrees about y has its front (-z) along -x, and the
    /// heading turns -z the same way; a tilt doesn't lean them.
    #[test]
    fn the_effects_stand_upright_at_the_hummers_heading() {
        let pose = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
        assert!((heading(pose) * Vec3::NEG_Z - Vec3::NEG_X).length() < 1e-5);
        let tilted = Mat4::from_rotation_y(0.7) * Mat4::from_rotation_x(0.3);
        assert!((heading(tilted) * Vec3::Y - Vec3::Y).length() < 1e-5);
        assert!((heading(tilted) * Vec3::Z - Quat::from_rotation_y(0.7) * Vec3::Z).length() < 1e-5);
    }
}
