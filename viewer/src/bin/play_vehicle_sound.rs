//! Vehicles: the hummer's sound (#639, under the vehicles epic #552): an engine that follows the speed and the throttle, tyre
//! skids, knocks when the body or a tyre strikes something, and the door at the take-over and the leave.
//!
//! **What the real game does: nothing.** Its hummers are silent scenery (`fv_hummer` has no sound-name, no base sound and no
//! attached effect, and none of the 25 placements has a sound-trigger on it) and never move, so the game's knock rule never
//! fires for one (todo/drafts/hummer-sound.md). Every sound here is a **stand-in from the game's own libraries**, played by
//! rules that are the demo's own, bar the knocks':
//!  - **Knocks follow the game's rule for physics bodies** (the world's collision listener, 0x16a7f0; vtable 0x39a7f8's slot 0,
//!    made at 0x16a2ba; likely, read statically): nothing at a relative speed of 3 m/s or under (0x39a848); else the intensity
//!    is min(1, (v - 3) / (40 - 3)) (0x3a5510), one of the four sounds of the two materials' pair plays (FUN_0012af30: one step
//!    of the shared LCG, its low two bits choose; the demo picks with `GameRandom::stirred`, as its other picks) at the volume
//!    intensity + 0.2 (0x3a4f90; the mixer clamps at 1) and a pitch of U[0,1) x 0.7 - 0.35 octaves (FUN_00233b90: 0x3a5154,
//!    0x3a5478), at the contact point, through FUN_0017c020 at once. The pair is the world-material record's table (+0x214,
//!    27 pairs of 0x18: the other's id, the effect type, four sounds; `Surface::collisions`). The loader fills it in the file's
//!    order (alphabetical by name) and the rule looks it up by the other's material id (0x16abb4): **a likely slip of the
//!    game's** that gives most pairs another material's sounds (`Surface::collision_by_slot`). The demo keys the pairs by the
//!    id the data labels them with (`Surface::collision`). The demo's own parts: the body is SOLID_METAL (the hummer's own
//!    collision surface is 196 triangles of it) and a tyre RUBBER; the two materials taken as (the hummer, what it struck); v is the
//!    speed along the surface's normal (the game takes the whole relative speed's length); a hummer knocks at most once
//!    every `KNOCK_GAP` for the body and for the tyres (the game's cap is 16 effect slots, all busy: no sound).
//!  - **The engine is the demo's own rule** on the game's one engine-like loop, h_1f936150 (`seismic_long_mono`, 4.01 s, a steady
//!    100-250 Hz rumble that loops without a click; e16's chopper, e34's flyby and e40's dropship play it): while the player rides
//!    it loops from the hummer's origin, its playback speed 2^(`PITCH_OCTAVES` x r) with r the "rev" (`rev_target`: the speed
//!    over the top speed, or `REV_ON_SPOT` of the pedal on the spot) followed with a lag (`REV_LAG`), its volume the entry's
//!    x (`VOLUME_FLOOR` + the rest x the rev or the pedal), by the entry's distances (30 / 125) from the listener. It fades in
//!    and out (`FADE_IN`, `FADE_OUT`). Only e16, e34 and e40 define it, so the other hummer maps read it from another level's
//!    libraries (`borrow`, `Game::load_sounds_from`).
//!  - **The skid is the demo's own rule**: the slide sound every world material has, h_0ef0b208 (0.75 s, a quiet high scrape that
//!    swells), played again at the wheel that works its grip hardest (`Squeal`: a hard turn or a hard stop, `squeal_level`) every
//!    `SKID_REPEAT` while it does, louder with the work, at the knock's random pitch.
//!  - **The doors are the demo's own rule**: metal_door_1 (h_1edc357e, 0.93 s, a heavy clunk) at the driver's door at the
//!    take-over and, for the player's own leave, at the leave; read from another level where the map's libraries lack it
//!    (m03_c and e16).
//!
//! The sounds go through the demo's usual paths: the engine is a looping voice of its own as the Minigun's spin loop is
//! (play_minigun.rs: `Voice` with its class's slider, the volume `Voice::own` set each frame, `BF_MUTE`), its pitch set live
//! on its sink; the knocks, skids and doors are `WorldSound`s played by play.rs `play_sounds` by their library entries'
//! distances from the listener (the ride's eye while it runs). All stop for a cutscene that has the world (`script::in_cutscene`,
//! which the level's end sets too), in the map editor's edit mode and after the player's death; leaving the map ends them.
//!
//! The systems run in the ride's schedule (`VehicleUpdate`, play_vehicles.rs) after the view, so no other schedule's order moves
//! (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).
//!
//! `BF_SOUND_LOG=1` logs the engine's start and stop, its playback speed and volume about every `LOG_EVERY` s, each knock the
//! rule takes or ignores with the pair it found, each skid and each door, besides play.rs's own line for each sound it plays.

use super::driving::{self, Controls, TOP_SPEED, REVERSE_SPEED};
use super::vehicles::{self, VehicleControl};
use super::*;

/// The hummer's engine loop: h_1f936150, `seismic_long_mono` (4.01 s, mono, 22050 Hz, streamed; its entry falloff 30,
/// h_fd40e332 125, volume 0.9), the data's one craft-engine loop: e16's escape chopper, e34's flyby and e40's dropship play it
/// (todo/drafts/hummer-sound.md). Defined in the libraries of e16, e34 and e40 only.
const ENGINE: u32 = 0x1F93_6150;
/// The tyres' squeal: h_0ef0b208, every world material's `slide` sound (0.75 s, a quiet high scrape that swells from -37 to
/// -27 dB, rms -31 dBFS, centroid 2.7 kHz; entry falloff 5, max distance 20, volume 1), in every library's memory bank.
const SKID: u32 = 0x0EF0_B208;
/// The door: h_1edc357e = h("metal_door_1") (0.93 s, a heavy clunk; entry 10 / 25 / 1, streamed), in the libraries of e10, m08_a, m08_b,
/// mp8, sdm_e10, sdm_m03 and others; not m03_c's or e16's.
const DOOR: u32 = 0x1EDC_357E;
/// The levels the engine is read from where the map's libraries lack it, in the order they're tried: e34's language bank is the
/// smallest of the three (2.8 MB, e40's 3.6, e16's 6.8).
const ENGINE_DONORS: [&str; 3] = ["e34", "e40", "e16"];
/// The levels the door is read from where the map's libraries lack it, in the order they're tried: the smallest language banks
/// of those that have it (mp8's 49 KB, sdm_m03's 27 KB, then sdm_e10's and e10's).
const DOOR_DONORS: [&str; 4] = ["mp8", "sdm_m03", "sdm_e10", "e10"];
/// The language of the streamed banks (`load_map`'s).
const LANG: &str = "en";

/// SOLID_METAL's world-material id (WMAT_SOLID_METAL, the game's name table at 0x4082e4-0x4084a0, numbered from WMAT_DEFAULT 0): the
/// hummer's body, whose collision surface is 196 triangles of it (todo/drafts/hummer-sound.md).
const SOLID_METAL: i64 = 3;
/// RUBBER's id (WMAT_RUBBER): the tyres, whose 256 collision triangles are it.
const RUBBER: i64 = 20;
/// The world materials' names by id, for the logs: the game's WMAT_ table (default.xbe 0x4082e4-0x4084a0, FLESH_FIREHOUND first,
/// DEFAULT last), reversed so that the index is the id.
const MATERIALS: [&str; 27] = [
    "DEFAULT", "CONCRETE", "HOLLOW_METAL", "SOLID_METAL", "GRASS", "DIRT", "SAND", "MUD", "STONE", "LEATHER", "SHRIKE_BUILDING", "SEER_BUILDING",
    "ROCK_SHADOON", "ROCK_SHRIKE", "ROCK_FERG", "BLUE_CRYSTAL", "WOOD_PLANK", "SOLID_WOOD", "PLANT", "GLASS", "RUBBER", "FLESH_HUMAN",
    "FLESH_MUTANT", "FLESH_SHRIKE", "FLESH_SYNTHETIC", "FLESH_SEER", "FLESH_FIREHOUND",
];

/// The game's knock rule: nothing at this relative speed (m/s) or under (0x39a848 = 3.0; 0x16a7f0).
const KNOCK_FROM: f32 = 3.0;
/// The relative speed (m/s) at which the intensity reaches 1 (0x3a5510 = 40.0): intensity = (v - 3) / (40 - 3), at most 1.
const KNOCK_TOP: f32 = 40.0;
/// What is added to the intensity for the volume (0x3a4f90 = 0.2): 0.2 at 3 m/s, 1 from 32.6 m/s (the mixer clamps at 1).
const KNOCK_VOLUME_ADD: f32 = 0.2;
/// The knock's pitch is a fraction in [0, 1) x this - `KNOCK_PITCH_MID` octaves (FUN_00233b90: 0x3a5154 = 0.7, 0x3a5478 = 0.35).
const KNOCK_PITCH_SPAN: f32 = 0.7;
/// Half the knock's pitch span: the pitch is within this many octaves of the sound's own.
const KNOCK_PITCH_MID: f32 = 0.35;
/// The longest a hummer's body (or its tyres) is let knock again (s): **invented**, in place of the game's cap of 16 effect slots
/// (a knock with none free makes no sound), so a bounce along a wall doesn't knock at every substep.
const KNOCK_GAP: f32 = 0.25;
/// The kind of sound request the sounds below are given (`WorldSound::kind`): none, as the game plays a knock directly through
/// FUN_0017c020 (no request, no kind, as play_weapon_voice.rs's `KIND_FIRE`), and the demo's own sounds with it.
const KIND_NONE: u8 = 0;

/// The engine's pitch rises this many octaves from idle (r = 0) to the top speed (r = 1): **invented**, the ticket's guess "0.8 of
/// an octave up at the top speed", to tune by ear.
const PITCH_OCTAVES: f32 = 0.8;
/// How far a throttle held on the spot raises the rev (a share of the top): **invented**, the ticket's guess ("raised toward
/// 0.3 x the throttle when it barely moves"): a rev on the spot.
const REV_ON_SPOT: f32 = 0.3;
/// The rev follows its target with this time constant (s): **invented**, the ticket's guess "a lag of about 0.3 s".
const REV_LAG: f32 = 0.3;
/// The share of the entry's volume the engine has at idle, and the rest it gains with the rev or the pedal (the larger): **invented**,
/// the ticket's "0.9 x (0.5 + 0.5 x max(r, throttle))".
const VOLUME_FLOOR: f32 = 0.5;
/// The engine's fade-in (s): **invented**, the Minigun's loop's `SPIN_FADE`.
const FADE_IN: f32 = 0.1;
/// The engine's fade-out at the leave, in a cutscene, and in the editor (s): **invented**, the ticket's "about 0.3 s".
const FADE_OUT: f32 = 0.3;
/// The speed along the front (m/s) under which the brake pedal is the engine's reverse pull and not a brake: play_driving.rs
/// `HOLD_SPEED`, which `pedal` reverses at.
const STOPPED: f32 = 0.3;
/// BF_SOUND_LOG's engine line comes this often (s of the game's clock).
const LOG_EVERY: f32 = 0.5;

/// The slowest (m/s) a hummer squeals at: **invented**, so a hummer held on a slope or crawling doesn't.
const SQUEAL_SPEED: f32 = 3.0;
/// What the turn's measure (`driving::Squeal::side`: the hummer's speed x its turn, against the grip's cornering, so 1 is all of it)
/// has to reach for the tyres to squeal: **invented** from what the tuning does (`play_driving.rs` test
/// `the_tyres_work_hard_in_a_hard_turn_and_a_hard_stop`, flat ground, 15 fps): rolling straight 0, a full lock at the top speed 0.64,
/// three quarters of a lock 0.48, half a lock 0.32, a full lock at 12 m/s 0.50, at 8 m/s 0.32. So a hard turn at speed squeals and a
/// gentle or a slow one doesn't.
const SIDE_FROM: f32 = 0.45;
/// The turn's measure at which the squeal is the loudest: **invented**, a full lock at the top speed (`SIDE_FROM`).
const SIDE_FULL: f32 = 0.65;
/// The share of its grip a wheel has to use along its heading, with the brakes (or the handbrake) holding it, for the tyres to
/// squeal: **invented**: a half brake from the top speed uses 0.21, a full brake 0.43, the handbrake with nobody driving at speed all
/// of it. So a hard stop squeals and a light brake doesn't.
const BRAKE_FROM: f32 = 0.35;
/// The brakes' measure at which the squeal is the loudest: **invented**, the limit of the grip (the handbrake at speed).
const BRAKE_FULL: f32 = 1.0;
/// How loud the squeal is at its threshold, a share of its loudest: **invented**.
const SKID_FLOOR: f32 = 0.5;
/// The squeal's gain over the entry's volume: **a guess**, to tune by ear. The wave is quiet (peak -16.3 dBFS, rms -31.1; the engine's
/// are -3.0 and -13.4) and the ride's camera is about 11 m from the wheel that squeals, where the entry's rolloff (min 5 m, max 20 m,
/// `distance_gain`) leaves 0.375 of it. 6 brings the wave's peak to 0.92 of full scale at the loudest level (+15.6 dB; the mixer here
/// doesn't clamp, `Mix::gain`) and to about a third of it at the camera's distance.
const SKID_GAIN: f32 = 6.0;
/// A squeal's sound is played again this often while the tyres squeal (s): **invented**, a little under its 0.75 s so two overlap.
const SKID_REPEAT: f32 = 0.5;

/// The hummer's sound's state: the engine of the ride, the ones fading out, the hummer last ridden and when each hummer last knocked
/// and skidded. The map's (`leave_map`).
#[derive(Resource, Default)]
pub(super) struct Hum {
    /// the engine while the player rides in a hummer and the world is not quiet
    engine: Option<Engine>,
    /// engines stopped, fading out
    fading: Vec<Fading>,
    /// the hummer ridden at the last look (a copy: the leave's door is told after the ride is over), for the take-over's and the
    /// leave's doors
    ridden: Option<vehicles::Vehicle>,
    /// when (sim time) each hummer's body (`false`) and tyres (`true`) last knocked: (its level object, tyres, time)
    knocked: Vec<(u32, bool, f32)>,
    /// when each hummer's skid sound was last played: (its level object, time)
    skidded: Vec<(u32, f32)>,
    /// the engine's and the door's sounds were looked for in other levels' libraries (`borrow`) after the map's own lacked one, so
    /// they aren't again
    tried: bool,
}

/// The engine of a ride.
struct Engine {
    /// its looping voice (none under BF_MUTE)
    voice: Option<Entity>,
    /// the hummer it sounds from (its level object)
    object: u32,
    /// its rev now (0..1), how long it has played (s: the fade-in), its own volume now and when it was last logged (sim time)
    rev: f32,
    age: f32,
    own: f32,
    logged: f32,
}

/// An engine stopped and fading out: its voice (none under BF_MUTE, where the fade is only logged), its own volume when it stopped and
/// the time left (s).
struct Fading {
    voice: Option<Entity>,
    own: f32,
    left: f32,
}

/// The engine's voice entity.
#[derive(Component)]
struct EngineVoice;

/// The sound's system, in the ride's schedule after its view (`place_view`: the listener the engine is heard from is the view's eye).
pub fn plugin(app: &mut App) {
    app.init_resource::<Hum>()
        .add_systems(vehicles::VehicleUpdate, hum.after(vehicles::place_view).run_if(in_state(AppState::Playing)));
}

/// Leaving the map (play.rs `end_play`): the state starts over (the voices go with the map's entities).
pub fn leave_map(hum: &mut Hum) {
    *hum = Hum::default();
}

/// Reads into `game` the sounds the hummer needs that the map's libraries lack (#639): the engine loop from e34, e40 or e16, the door
/// from mp8, sdm_m03, sdm_e10 or e10 (`Game::load_sounds_from`: what the map's own libraries have is left alone). Called at a map's
/// load where it has a hummer (play.rs `load_map`) and, for a hummer the map editor placed on a map that has none, at the first ride.
/// Returns what it found and where from; BF_SOUND_LOG says so.
pub fn borrow(game: &mut Game) -> Vec<(u32, String)> {
    let mut found = game.load_sounds_from(&data_dir(), &ENGINE_DONORS, LANG, &[ENGINE]);
    found.extend(game.load_sounds_from(&data_dir(), &DOOR_DONORS, LANG, &[DOOR]));
    if std::env::var("BF_SOUND_LOG").is_ok() {
        for (id, from) in &found {
            println!("sound {id:08x}: the hummer's {} read from {from}'s libraries (the map's own lack it)", if *id == ENGINE { "engine" } else { "door" });
        }
        for (id, what) in [(ENGINE, "engine"), (DOOR, "door")] {
            if !game.sounds.has(id) {
                println!("sound {id:08x}: the hummer's {what} is in no library tried: none plays");
            }
        }
    }
    found
}

/// The game's knock rule for a relative speed `v` (0x16a7f0): None at `KNOCK_FROM` or under, else (the intensity, the volume).
fn knock_rule(v: f32) -> Option<(f32, f32)> {
    if v.is_nan() || v <= KNOCK_FROM {
        return None;
    }
    let intensity = ((v - KNOCK_FROM) / (KNOCK_TOP - KNOCK_FROM)).min(1.0);
    Some((intensity, (intensity + KNOCK_VOLUME_ADD).min(1.0)))
}

/// The knock's pitch (octaves) for a fraction `u` in [0, 1): `u` x `KNOCK_PITCH_SPAN` - `KNOCK_PITCH_MID` (FUN_00233b90).
fn knock_pitch(u: f32) -> f32 {
    u * KNOCK_PITCH_SPAN - KNOCK_PITCH_MID
}

/// The sound of a pair's four that a draw `pick` chooses: its low two bits (FUN_0012af30), or the sounds there are if fewer; None for a
/// pair with none (silent).
fn pick_sound(sounds: &[u32], pick: u32) -> Option<u32> {
    (!sounds.is_empty()).then(|| sounds[(pick & 3) as usize % sounds.len()])
}

/// How hard the player pushes the engine (0..1): the throttle, or the brake pedal while the hummer is stopped or going backward, which
/// pulls it backward (play_driving.rs `pedal`); a brake at speed forward is no push.
fn effort(c: Controls, forward: f32) -> f32 {
    let (throttle, brake) = (c.throttle.clamp(0.0, 1.0), c.brake.clamp(0.0, 1.0));
    if throttle > 0.0 {
        throttle
    } else if forward < STOPPED {
        brake
    } else {
        0.0
    }
}

/// The engine's rev it is heading for (0..1): the speed over the top speed of the way it goes (`TOP_SPEED` forward, `REVERSE_SPEED`
/// back), or `REV_ON_SPOT` of the push if that is more (a rev on the spot). **Invented.**
fn rev_target(forward: f32, push: f32) -> f32 {
    let top = if forward >= 0.0 { TOP_SPEED } else { REVERSE_SPEED };
    (forward.abs() / top).max(REV_ON_SPOT * push).clamp(0.0, 1.0)
}

/// The rev after `dt` s heading for `target`: a lag of `REV_LAG` (exponential, so it is the same at any frame rate). **Invented.**
fn follow(rev: f32, target: f32, dt: f32) -> f32 {
    rev + (target - rev) * (1.0 - (-dt / REV_LAG).exp())
}

/// The engine's playback speed at `rev`: 2^(`PITCH_OCTAVES` x rev), the wave's own at idle. **Invented.**
fn playback_speed(rev: f32) -> f32 {
    2f32.powf(PITCH_OCTAVES * rev)
}

/// The engine's own volume (before the distance and the fade): the entry's `volume` x (`VOLUME_FLOOR` + the rest x the larger of the
/// rev and the push). **Invented.**
fn engine_volume(volume: f32, rev: f32, push: f32) -> f32 {
    volume * (VOLUME_FLOOR + (1.0 - VOLUME_FLOOR) * rev.max(push))
}

/// Whether the tyres squeal for what the hummer's tyres did (`driving::Squeal`: `side` the turn's measure, `brake` the share of its grip
/// a wheel used along its heading under the brakes) at `speed` (m/s), and how loud, a share of the loudest (`SKID_FLOOR` at a
/// threshold to 1 at `SIDE_FULL` or `BRAKE_FULL`). **Invented** (`SIDE_FROM`, `BRAKE_FROM`, `SQUEAL_SPEED`).
fn squeal_level(side: f32, brake: f32, speed: f32) -> Option<f32> {
    if speed < SQUEAL_SPEED {
        return None;
    }
    let over = |used: f32, from: f32, full: f32| (used - from) / (full - from);
    let x = over(side, SIDE_FROM, SIDE_FULL).max(over(brake, BRAKE_FROM, BRAKE_FULL));
    (x >= 0.0).then(|| SKID_FLOOR + (1.0 - SKID_FLOOR) * x.min(1.0))
}

/// A world material's name for the logs.
fn material_name(id: i64) -> &'static str {
    usize::try_from(id).ok().and_then(|i| MATERIALS.get(i)).copied().unwrap_or("?")
}

/// How loud a sound is heard `d` m from the listener by its library entry's distances (the rolloff, `distance_gain`; a 2D entry, min
/// distance -1, at full): the engine's own volume's distance share.
fn heard_at(d: f32, entry: Option<bf_viewer::bf::audio::SoundParams>) -> f32 {
    entry.map_or(1.0, |e| if e.min_distance >= 0.0 { triggers::sounds::distance_gain(d, e.min_distance, e.max_distance) } else { 1.0 })
}

/// The frame's sound of the hummers (`VehicleUpdate`, after the view): the door at a take-over and a leave, the engine of the ride
/// (started, followed, stopped), and each hummer's impacts and squeals taken from the driving (`Driving::hear`: drained every frame,
/// quiet or not, so none is heard late).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hum(mut commands: Commands, time: Res<Time>, ctl: Res<VehicleControl>, mut driving: ResMut<driving::Driving>, mut hum: ResMut<Hum>,
       mut player: ResMut<Player>, mut game: ResMut<GameData>, mut cache: ResMut<SoundCache>, mut sources: ResMut<Assets<AudioSource>>,
       mut random: ResMut<GameRandom>, settings: Res<Settings>, mode: Res<State<editor::EditorMode>>,
       mut voices: Query<&mut sound_classes::Voice, With<EngineVoice>>, sinks: Query<&AudioSink, With<EngineVoice>>) {
    let dt = frame_dt(&time);
    let now = player.sim_time;
    let (log, mute) = (std::env::var("BF_SOUND_LOG").is_ok(), std::env::var("BF_MUTE").is_ok());
    let heard = driving.hear();
    let riding = ctl.riding().cloned();
    // (a cutscene has the world: the level's end sets the bit too; the editor's edit mode has no character; a dead player's world is over)
    let quiet = script::in_cutscene() || player.dead || *mode.get() == editor::EditorMode::Edit;
    let mix = sound_classes::Mix::from_settings(&settings);
    let hum = &mut *hum;

    // the engines stopped fade out as the clock runs
    for f in &mut hum.fading {
        f.left -= dt;
        let own = f.own * (f.left / FADE_OUT).clamp(0.0, 1.0);
        if let Some(voice) = f.voice {
            if let Ok(mut v) = voices.get_mut(voice) {
                v.own = own;
            }
            if f.left <= 0.0 {
                commands.entity(voice).try_despawn();
            }
        }
        if log && dt > 0.0 {
            println!("t={now:6.2} sound {ENGINE:08x} the hummer's engine fades out: volume {own:.2} ({:.2} of the {:.2} it stopped at)", (f.left / FADE_OUT).clamp(0.0, 1.0), f.own);
        }
    }
    hum.fading.retain(|f| f.left > 0.0);

    // the doors: at the take-over (a ride begins) and at the player's own leave
    let mut doors = vec![];
    if let (Some(v), None) = (&riding, &hum.ridden) {
        doors.push((v.driver_door(v.place()), "take-over"));
    }
    if let Some((v, vehicles::End::Button)) = ctl.ended() {
        doors.push((v.driver_door(v.place()), "leave"));
    }
    hum.ridden = riding.clone();
    // (a hummer the map editor placed on a map that has none: what the map's libraries lack is read at the first ride, once)
    if riding.is_some() && !quiet && !hum.tried && !(game.0.sounds.has(ENGINE) && game.0.sounds.has(DOOR)) {
        hum.tried = true;
        borrow(&mut game.0);
    }
    if !quiet {
        for (at, when) in doors {
            let have = game.0.sounds.has(DOOR);
            if log {
                println!("t={now:6.2} sound {DOOR:08x} the hummer's door at the {when}, at {at:.2}{}", if have { "" } else { ": no door sound in the loaded libraries" });
            }
            if have {
                player.world_sounds.push(WorldSound { id: DOOR, at: Some(at), volume: None, pitch: 0.0, kind: KIND_NONE, gait: 0.0 });
            }
        }
    }

    // the engine: while the player rides and the world is not quiet
    match (&riding, quiet) {
        (Some(v), false) => {
            let object = v.object as u32;
            if hum.engine.as_ref().is_some_and(|e| e.object != object) {
                stop_engine(hum, now, log, "another hummer");
            }
            if hum.engine.is_none() {
                let handle = cache.0.entry(ENGINE).or_insert_with(|| game.0.sounds.wav(ENGINE).map(|w| sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }))).clone();
                let class = sound_classes::voice_class(&game.0.sounds, ENGINE);
                let voice = handle.clone().filter(|_| !mute).map(|h| {
                    commands.spawn((AudioPlayer::new(h), PlaybackSettings::LOOP, sound_classes::Voice::new(class, 0.0), EngineVoice, Name::new("hummer engine"))).id()
                });
                if log {
                    println!("t={now:6.2} sound {ENGINE:08x} looping (the hummer's engine, {}){}{} [{}]", vehicles::name_of(v.name),
                             match game.0.borrowed_sounds.iter().find(|b| b.0 == ENGINE) { Some((_, from)) => format!(", read from {from}'s libraries"), None => String::new() },
                             if mute { ": BF_MUTE" } else if handle.is_none() { ": no sample data" } else { "" }, sound_classes::describe(mix, class, 0.0));
                }
                hum.engine = Some(Engine { voice, object, rev: 0.0, age: 0.0, own: 0.0, logged: f32::NEG_INFINITY });
            }
            // what the driving made of this frame, for this hummer (none yet before its first push: at rest)
            let car = heard.iter().find(|h| h.object == object);
            let (forward, controls, origin) = car.map_or((0.0, Controls::default(), v.place().w_axis.truncate()), |h| (h.forward, h.controls, h.origin));
            let push = effort(controls, forward);
            let target = rev_target(forward, push);
            let entry = game.0.sounds.params(ENGINE);
            let listener = vehicles::listener().unwrap_or(player.position);
            let gain = heard_at(listener.distance(origin), entry);
            let e = hum.engine.as_mut().expect("made above");
            if dt > 0.0 {
                e.rev = follow(e.rev, target, dt);
                e.age += dt;
            }
            let speed = playback_speed(e.rev);
            let volume = engine_volume(entry.map_or(1.0, |p| p.volume), e.rev, push);
            e.own = volume * gain * (e.age / FADE_IN).min(1.0);
            if let Some(voice) = e.voice {
                if let Ok(mut vo) = voices.get_mut(voice) {
                    vo.own = e.own;
                }
                if let Ok(sink) = sinks.get(voice) {
                    sink.set_speed(speed);
                }
            }
            if log && now - e.logged >= LOG_EVERY {
                e.logged = now;
                println!("t={now:6.2} sound {ENGINE:08x} the hummer's engine: speed {forward:5.2} m/s, throttle {:.2} brake {:.2}: rev {:.2}, playback speed {speed:.3} ({:+.2} oct), volume {:.2} \
                          (the entry's {:.2} at the rev, x {gain:.2} at {:.1} m from the listener, fade {:.2}) [{}]",
                         controls.throttle, controls.brake, e.rev, speed.log2(), e.own, volume, listener.distance(origin), (e.age / FADE_IN).min(1.0),
                         sound_classes::describe(mix, sound_classes::voice_class(&game.0.sounds, ENGINE), e.own));
            }
        }
        _ => {
            let why = if riding.is_none() { "the ride is over" } else { "the world is quiet" };
            stop_engine(hum, now, log, why);
        }
    }

    // the impacts and the squeals of every hummer that was stepped (not under a pause, a cutscene, the editor or after a death)
    if quiet || dt <= 0.0 {
        return;
    }
    let sounds = &game.0.sounds;
    let class = sound_classes::voice_class(sounds, SKID);
    for h in &heard {
        for k in &h.knocks {
            let (a, what) = if k.tyre { (RUBBER, "tyre") } else { (SOLID_METAL, "body") };
            let b = i64::from(k.material);
            let line = |s: &str| println!("t={now:6.2} hummer knock ({what}, {}): {:.2} m/s into {} ({}) at {:.2}: {s}", vehicles::name_of(h.name), k.speed, material_name(b), b, k.at);
            let Some((intensity, volume)) = knock_rule(k.speed) else {
                if log {
                    line(&format!("none: {:.2} m/s is {KNOCK_FROM} or under (0x16a7f0)", k.speed));
                }
                continue;
            };
            // (the pair by the id the data labels it with: the game's lookup by number would give another's, `Surface::collision_by_slot`)
            let pair = game.0.surfaces.iter().find(|s| s.id == a).and_then(|s| s.collision(b));
            let Some(id) = pair.and_then(|p| pick_sound(&p.sounds, random.stirred())) else {
                if log {
                    line(&format!("intensity {intensity:.2}: {} x {} has no sound", material_name(a), material_name(b)));
                }
                continue;
            };
            if let Some(last) = hum.knocked.iter_mut().find(|(o, t, _)| *o == h.object && *t == k.tyre) {
                if now - last.2 < KNOCK_GAP {
                    if log {
                        line(&format!("held: the last was {:.2} s ago (KNOCK_GAP {KNOCK_GAP})", now - last.2));
                    }
                    continue;
                }
                last.2 = now;
            } else {
                hum.knocked.push((h.object, k.tyre, now));
            }
            let pitch = knock_pitch(random.unit());
            if log {
                line(&format!("intensity {intensity:.2}, volume {volume:.2}, pitch {pitch:+.3} oct: {} x {}'s sound {id:08x}", material_name(a), material_name(b)));
            }
            player.world_sounds.push(WorldSound { id, at: Some(k.at), volume: Some(volume), pitch, kind: KIND_NONE, gait: 0.0 });
        }
        if let Some(level) = squeal_level(h.squeal.side, h.squeal.brake, h.speed) {
            if hum.skidded.iter().find(|(o, _)| *o == h.object).is_none_or(|(_, t)| now - t >= SKID_REPEAT) {
                match hum.skidded.iter_mut().find(|(o, _)| *o == h.object) {
                    Some(s) => s.1 = now,
                    None => hum.skidded.push((h.object, now)),
                }
                let (volume, pitch) = (SKID_GAIN * level, knock_pitch(random.unit()));
                if log {
                    println!("t={now:6.2} sound {SKID:08x} the hummer's skid ({}): {:.1} m/s, turn {:.2} of the grip's cornering, brakes {:.2} of a wheel's grip: volume {volume:.2} ({level:.2} of the loudest x {SKID_GAIN}), \
                              pitch {pitch:+.3} oct, at {:.2} [{}]", vehicles::name_of(h.name), h.speed, h.squeal.side, h.squeal.brake, h.squeal.at, sound_classes::describe(mix, class, volume));
                }
                player.world_sounds.push(WorldSound { id: SKID, at: Some(h.squeal.at), volume: Some(volume), pitch, kind: KIND_NONE, gait: 0.0 });
            }
        }
    }
}

/// The engine stops (`why` for the log): its voice fades out over `FADE_OUT` where it stands. Nothing if there is none.
fn stop_engine(hum: &mut Hum, now: f32, log: bool, why: &str) {
    let Some(e) = hum.engine.take() else { return };
    if log {
        println!("t={now:6.2} sound {ENGINE:08x} stops (the hummer's engine, {why}; fading out over {FADE_OUT} s)");
    }
    hum.fading.push(Fading { voice: e.voice, own: e.own, left: FADE_OUT });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's rule (0x16a7f0): nothing at 3 m/s or under; just over it, the intensity near 0 and the volume 0.2; the intensity
    /// (v - 3) / 37 at 20 m/s (0.459) and the volume 0.659; full at 40 m/s and over (the volume clamped at 1, from 32.6 m/s).
    #[test]
    fn the_knock_rule_is_the_games() {
        assert_eq!(knock_rule(0.0), None);
        assert_eq!(knock_rule(3.0), None);
        assert_eq!(knock_rule(f32::NAN), None);
        let (i, v) = knock_rule(3.01).unwrap();
        assert!(i < 0.001 && (v - 0.2).abs() < 0.001, "{i} {v}");
        let (i, v) = knock_rule(20.0).unwrap();
        assert!((i - 17.0 / 37.0).abs() < 1e-6 && (v - (17.0 / 37.0 + 0.2)).abs() < 1e-6, "{i} {v}");
        assert_eq!(knock_rule(40.0), Some((1.0, 1.0)));
        assert_eq!(knock_rule(1000.0), Some((1.0, 1.0)));
        // (the volume is full from the intensity 0.8, at 3 + 0.8 x 37 = 32.6 m/s)
        assert_eq!(knock_rule(32.7).map(|k| k.1), Some(1.0));
        assert!(knock_rule(32.5).unwrap().1 < 1.0);
    }

    /// The pitch is within 0.35 octave of the sound's own: the fraction of [0, 1) x 0.7 - 0.35. The pick is the low two bits, one of the
    /// four sounds; a silent pair picks none.
    #[test]
    fn the_pitch_and_the_pick() {
        assert_eq!(knock_pitch(0.0), -0.35);
        assert!((knock_pitch(0.5)).abs() < 1e-6);
        assert!(knock_pitch(0.999_999) < 0.35 && knock_pitch(0.999_999) > 0.349);
        let four = [10, 11, 12, 13];
        assert_eq!((0..8).map(|k| pick_sound(&four, k).unwrap()).collect::<Vec<_>>(), vec![10, 11, 12, 13, 10, 11, 12, 13]);
        assert_eq!(pick_sound(&four, 0xFFFF_FFFF), Some(13));
        assert_eq!(pick_sound(&[7, 8], 3), Some(8));
        assert_eq!(pick_sound(&[], 2), None);
    }

    /// The engine's rev: idle at a stop; the speed over the top speed (forward 15, back 5) at speed; a throttle on the spot gives 0.3 of it;
    /// the brake at a stop is the reverse pull and a brake at speed forward no push.
    #[test]
    fn the_engine_follows_the_speed_and_the_pedal() {
        let throttle = |t: f32| Controls { throttle: t, driver: true, ..default() };
        let brake = |b: f32| Controls { brake: b, driver: true, ..default() };
        assert_eq!(rev_target(0.0, 0.0), 0.0);
        assert!((rev_target(7.5, 0.0) - 0.5).abs() < 1e-6);
        assert_eq!(rev_target(15.0, 1.0), 1.0);
        assert_eq!(rev_target(20.0, 0.0), 1.0);
        assert!((rev_target(-2.5, 0.0) - 0.5).abs() < 1e-6);
        assert_eq!(rev_target(-5.0, 0.0), 1.0);
        assert!((rev_target(0.0, 1.0) - 0.3).abs() < 1e-6);
        assert!((rev_target(0.0, 0.5) - 0.15).abs() < 1e-6);
        assert!((rev_target(3.0, 1.0) - 0.3).abs() < 1e-6, "the on-the-spot rev is a floor: {}", rev_target(3.0, 1.0));
        assert_eq!(effort(throttle(0.7), 5.0), 0.7);
        assert_eq!(effort(brake(1.0), 0.0), 1.0);
        assert_eq!(effort(brake(1.0), -2.0), 1.0);
        assert_eq!(effort(brake(1.0), 8.0), 0.0);
        assert_eq!(effort(Controls::default(), 0.0), 0.0);
    }

    /// The lag: the rev gets 63% of the way in `REV_LAG` s and 95% in three, whatever the frame (one frame of 0.3 s or 20 of 0.015); the
    /// playback speed is 1 at idle, 2^0.8 = 1.741 at the top; the volume the entry's x 0.5 at idle to x 1 at full (the larger of the
    /// rev and the pedal).
    #[test]
    fn the_rev_lags_and_the_pitch_and_volume_follow_it() {
        let once = follow(0.0, 1.0, REV_LAG);
        assert!((once - (1.0 - (-1.0f32).exp())).abs() < 1e-6, "{once}");
        let mut many = 0.0;
        for _ in 0..20 {
            many = follow(many, 1.0, REV_LAG / 20.0);
        }
        assert!((many - once).abs() < 1e-5, "{many} {once}");
        let mut r = 0.0;
        for _ in 0..3 * 20 {
            r = follow(r, 1.0, REV_LAG / 20.0);
        }
        assert!(r > 0.95 && r < 0.96, "{r}");
        assert_eq!(playback_speed(0.0), 1.0);
        assert!((playback_speed(1.0) - 1.7411).abs() < 1e-3);
        assert!((playback_speed(0.5) - 2f32.powf(0.4)).abs() < 1e-6);
        assert!((engine_volume(0.9, 0.0, 0.0) - 0.45).abs() < 1e-6);
        assert!((engine_volume(0.9, 1.0, 0.0) - 0.9).abs() < 1e-6);
        assert!((engine_volume(0.9, 0.2, 1.0) - 0.9).abs() < 1e-6, "the pedal alone brings it up");
    }

    /// The squeal: none under 3 m/s or while the tyres work little (rolling straight 0, a half lock 0.32 across, a light brake 0.21
    /// along); a full brake from the top speed (0.43 along) and a hard turn (a full lock 0.64 across, three quarters of a lock 0.48)
    /// squeal, louder as they work, the loudest from `SIDE_FULL` and `BRAKE_FULL`.
    #[test]
    fn the_tyres_squeal_when_they_work_hard() {
        assert_eq!(squeal_level(0.9, 0.0, 2.9), None);
        assert_eq!(squeal_level(0.0, 0.0, 15.0), None);
        assert_eq!(squeal_level(0.32, 0.0, 15.0), None);
        assert_eq!(squeal_level(0.32, 0.21, 15.0), None);
        let full_brake = squeal_level(0.0, 0.43, 15.0).expect("a full brake squeals");
        let three_quarters = squeal_level(0.48, 0.0, 15.0).expect("three quarters of a lock squeals");
        let full_lock = squeal_level(0.64, 0.0, 15.0).expect("a full lock squeals");
        assert!(full_brake >= SKID_FLOOR && three_quarters > SKID_FLOOR && full_lock > three_quarters && full_lock < 1.0, "{full_brake} {three_quarters} {full_lock}");
        assert_eq!(squeal_level(SIDE_FULL, 0.0, 15.0), Some(1.0));
        assert_eq!(squeal_level(0.0, BRAKE_FULL, 15.0), Some(1.0));
        assert_eq!(squeal_level(2.0, 2.0, 15.0), Some(1.0));
        assert_eq!(squeal_level(SIDE_FROM, 0.0, 15.0), Some(SKID_FLOOR));
        assert_eq!(squeal_level(0.0, BRAKE_FROM, 15.0), Some(SKID_FLOOR));
    }

    /// The materials' names are the game's ids (WMAT_ table: 0 DEFAULT, 3 SOLID_METAL, 20 RUBBER, 26 FLESH_FIREHOUND).
    #[test]
    fn the_materials_are_named_by_id() {
        assert_eq!(material_name(0), "DEFAULT");
        assert_eq!(material_name(SOLID_METAL), "SOLID_METAL");
        assert_eq!(material_name(RUBBER), "RUBBER");
        assert_eq!(material_name(1), "CONCRETE");
        assert_eq!(material_name(5), "DIRT");
        assert_eq!(material_name(26), "FLESH_FIREHOUND");
        assert_eq!(material_name(27), "?");
        assert_eq!(material_name(-1), "?");
    }
}
