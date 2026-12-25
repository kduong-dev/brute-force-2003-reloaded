//! Vehicles: the hummer's horn (#645, under the vehicles epic #552): a button aboard that sounds a stand-in horn from the hummer, one
//! toot for a tap and a toot every wave's length for a hold.
//!
//! **What the real game does: nothing.** Its hummers are silent scenery nobody drives, so it has no horn: no sound id, no string and no
//! virtual button for one (`todo/645-hummer-horn/leads.md` §1: every non-speech wave of all 61 sound libraries was decoded and measured,
//! and the names a horn could have, `horn`, `honk`, `klaxon`, `car_horn` and the rest, were hashed against every sound id and file hash;
//! the one hit is `alarm_1`). Everything here is the demo's own, by the product owner's choices of 2026-12-10:
//!  - **The sound is `alarm_1`**, h_f52fb5cd (`HORN`): a buzzy two-tone klaxon, "BAAP", 1.062 s, the data's most horn-like wave. e16 loops it
//!    as its base alarm and m08_b and sdm_e34 play it as an alarm too, so a player who knows those maps will know the sound. It is in the
//!    libraries of e16, m08_b and sdm_e34 only, so the other six hummer maps read it from sdm_e34's (`borrow`, `Game::load_sounds_from`,
//!    as play_vehicle_sound.rs does the engine's loop and the door).
//!  - **A tap toots, a hold repeats.** A press starts a looping voice of the wave at once; letting go fades it out over `FADE_OUT`. A tap is
//!    a toot of the wave's beginning, its steady part (the wave holds within 2 dB of its loudest from 0.00 to 0.55 s); a hold plays the
//!    wave through and round again, "BAAP ... BAAP ...", every 1.062 s, the wave's own rhythm: its tail dies to nothing and its start
//!    is instant, so the loop has no seam to click (the first sample is -2 and the last 12 are 0). **A tap shorter than `MIN_TOOT` still
//!    plays `MIN_TOOT`**, so a click of the button is a short honk and not a blip: the press holds the voice up that long and the fade
//!    comes after. A press again within it goes on as the same toot. One voice sounds at a time; the one fading out as the next begins
//!    is gone in `FADE_OUT` and a frame (the last, at no volume, so the wave isn't cut at a step's volume), so mashing the button never stacks
//!    into noise (at most two voices, for about 0.07 s).
//!  - **The buttons: the pad's left-stick click (L3) and the keyboard's H**, while the player rides a hummer (`VehicleControl::riding`; there
//!    is no seat but the driver's). L3 is the console horn's usual place (Halo 2's Warthog, GTA) and is the crouch on foot, a button the
//!    ride doesn't read; H is "H for horn". Both were checked to do nothing else aboard: the body is parked (`script::blocks_input`) and
//!    returns before play.rs's H (the help toggle, drawn on the `--test` map only) and before the crouch, no level script listens for VB 11
//!    (the game's 38 input-triggers read VB 5, 6, 7, 9, 10, 12-17, 34, 36, 62 and 63, on the tutorial and m01_a, and no hummer map has one),
//!    and the map editor's own H is its help in edit mode, where the horn is off. They are read here, directly, as play_driving.rs reads
//!    the pedals; the other key for VB 11, Z, doesn't sound it.
//!  - **A press only counts as one when it begins in a running frame**: a button held since before the ride or through a pause or a
//!    cutscene makes no toot until it is let go and pressed again.
//!  - **Where and how loud**: from the hummer's origin, by the entry's distances (`falloff` 15, max distance 60, no volume attribute, so the
//!    reader's 1.0) from the listener, the ride's eye 9.6 m away, so always at full; it is a sound effect (class sfx), under the
//!    Sound Effects slider and Master (#508). The wave is not pitched or mixed with the engine.
//!  - **Quiet**: no toot while a cutscene has the world (`script::in_cutscene`, which the level's end sets too), in the map editor's edit mode, after
//!    the player's death, or while the Squad Command menu is up (as `driving::controls`' `blocked`: the menu has the controls). **Under the
//!    pause menu** nothing is read or changed and every sink is paused (play_pause_menu.rs `hold`), this one's too: a toot goes on from where
//!    it stopped. **The map editor's freeze** (#192, F7) is the same: play_editor_freeze.rs `apply` pauses the world's voices, this one's too.
//!    **Under another menu that has the game's clock** (the Squad Command menu once it is open, the objectives menu, a tutorial
//!    panel, the item list: `frame_dt` is 0, no button is read and the sinks play on) a toot stops, its fade run on the real step
//!    (`Clock::Held`), as a hold would otherwise sound for as long as the menu is up; a button held through it makes no toot until it is let
//!    go and pressed again. `BF_CAPTURE_FREEZE`'s hold on the clock (a test tool) counts as one of these menus: the toot stops. A toot
//!    sounding as one of these begins, or as the ride ends (A, a hand-over, the hummer's wreck, the body's death, the level's end), fades out
//!    over `FADE_OUT`. `BF_MUTE` makes no voice and keeps the log. Leaving the map starts the state over (`leave_map`, on `OnExit(Playing)`)
//!    and despawns the voice with the map's other entities (play.rs `end_play`). A flooded hummer (the liquid over the top of its hull, or a
//!    hub in lava: #650, #1003, play_vehicle_liquid.rs)
//!    has a dead horn, its electrics drowned with the engine: a toot sounding stops, "the hummer is flooded" in the log, and a press does nothing
//!    (the demo's own choice, with the engine's). A wading hummer keeps its horn.
//!
//! **Not done** (out of scope): enemies hearing the horn. The game's hummer posts no noise to the AI (the hearing rule FUN_0004d230 has three
//! callers: a footstep, a gun's round, a grenade); a horn would be EVT_SOUND_ENEMY_NOISE (49), which six personalities answer with
//! GOAL_INVESTIGATE or INVESTIGATE_GUARD and the line 18187d61, "did you hear that?": a design for a ticket of its own (leads.md §3).
//!
//! The system runs in the ride's schedule (`VehicleUpdate`, play_vehicles.rs) after the view (play_vehicle_camera.rs, #556) as the hummer's
//! other sounds do, so no other schedule's order moves (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).
//!
//! Test hook: `BF_TEST_HORN=<s>[,<hold s>][;<s>[,<hold s>]...]` holds the horn button (L3 and H's twin) from the controlled character's clock
//! `s` for `hold` s (0.1 s, a tap, by default; at least the first frame from `s`, a hold shorter than a frame too), as `BF_TEST_VB` holds a
//! virtual button. It counts only aboard, with the world not quiet, as the button does. `BF_SOUND_LOG=1` logs the toot's start (what
//! pressed it, the voice's class and gain), the release, a press that goes on the same toot, each time round of the wave, the stop and
//! the fade frame by frame, and the borrow at the map's load.

use super::vehicles::{self, VehicleControl};
use super::*;

/// The horn: h_f52fb5cd = h("alarm_1") (the name recovered by hashing), the data's most horn-like wave: a buzzy two-tone klaxon, mono, 22050 Hz,
/// Xbox ADPCM in memory, 23,424 samples = 1.062 s; partials at 551 and 845 Hz (a fifth apart, which reads as a two-tone horn), an instant start
/// and a level within 2 dB of its loudest (-14.7 dBFS rms) from 0.00 to 0.55 s, then a decay to nothing; peak -6.7 dBFS. Its library entry
/// is `sfx`, falloff 15, max distance 60 and no volume attribute (the reader's 1.0), the same in e16's, m08_b's and sdm_e34's libraries (the
/// last's is sounds-sdm_e34.xml:518). e16 plays it looped as its base alarm. todo/645-hummer-horn/leads.md §1.
pub(super) const HORN: u32 = 0xF52F_B5CD;
/// The levels the horn is read from where the map's libraries lack it (every hummer map but e16 and m08_b), in the order they're tried: the
/// least a read costs first, as play_vehicle_sound.rs `ENGINE_DONORS` orders them (the level's archive, which `Archive::open` unpacks whole, plus
/// its language bank): sdm_e34 7.5 MB (6.7 + 0.8), m08_b 14.3 (8.5 + 5.9), e16 16.3 (9.5 + 6.8). sdm_e34 has it, so it is the only one read.
const HORN_DONORS: [&str; 3] = ["sdm_e34", "m08_b", "e16"];
/// The language of the streamed banks (`load_map`'s).
const LANG: &str = "en";

/// The shortest a press plays (s): **invented**. The PO chose "tap toots, hold repeats"; that a tap plays at least this long, and the 0.3 s, are the
/// developer's reading of that choice, not the PO's words. The wave is steady for its first 0.55 s (the 50 ms rms levels run -16.6 to -14.7 dBFS), so
/// a cut anywhere in it followed by the fade is clean; 0.3 s is the analyst's "short press" preview (leads.md: two taps of 0.30 s with a 40 ms fade),
/// about what a tapped car horn gives. A human tap on a pad is 0.08 to 0.15 s, which alone would be a blip, so a press is kept up to this long and
/// the fade comes after.
const MIN_TOOT: f32 = 0.3;
/// The fade-out of a toot as it ends (s): **invented**, the leads' 0.05, "to avoid a click" at a cut in the wave's steady part; three
/// volume steps at 60 frames a second (the sink's volume is set a frame at a time).
const FADE_OUT: f32 = 0.05;
/// The pad's button for the horn: the left stick's click, L3 (VB 11's, the crouch on foot: play_hints.rs `BINDINGS`). **The demo's own.**
const HORN_PAD: GamepadButton = GamepadButton::LeftThumb;
/// The keyboard's key for the horn: H. **The demo's own** (on foot it toggles the help on the `--test` map, play.rs `update_player`).
const HORN_KEY: KeyCode = KeyCode::KeyH;
/// BF_TEST_HORN's default hold (s): `BF_TEST_VB`'s (play_hints.rs `TEST_HOLD`), a tap.
const TEST_HOLD: f32 = 0.1;
/// How far apart two sim times may be and still be the same frame's (the clock adds 1/15 s a frame in f32): play_turret_gun.rs `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;

/// The horn's state: the toot sounding, the ones stopped and fading out, and whether the button was down at the last running frame. The map's
/// (`leave_map` starts it over).
#[derive(Resource, Default)]
pub(super) struct Horn {
    /// the toot being made while the player rides in a hummer and the world is not quiet
    sounding: Option<Sounding>,
    /// toots stopped, fading out
    fading: Vec<Fading>,
    /// the button (pad, key or hook) was down at the last running frame: a press is the frame it goes down from up
    was_down: bool,
}

/// What a toot is in time: when its press began (sim time) and when the button was let go (None while it is down). Plain values, so the rules
/// of `step` are unit-tested.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Toot {
    since: f32,
    released: Option<f32>,
}

impl Toot {
    /// When the toot ends and its fade begins: its release, but not before `MIN_TOOT` after its press. None while the button is down.
    fn ends_at(&self) -> Option<f32> {
        self.released.map(|r| r.max(self.since + MIN_TOOT))
    }
}

/// What a frame did to the toot (`step`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Moments {
    /// a press began a toot
    began: bool,
    /// the button was let go
    released: bool,
    /// the button was pressed again before the toot ended: it goes on as the same toot
    again: bool,
    /// the toot ended: its fade begins
    over: bool,
}

/// The toot of a frame at sim time `now`, with the button's level `down` and whether this frame is its press (`edge`: down from up): a press
/// with no toot begins one; the button let go marks the release; a press before the toot has ended takes the release back; the toot ends
/// at its release or `MIN_TOOT` after its press, whichever is later. A button down with no toot and no press (held since before the ride)
/// begins nothing. The rules are the demo's own (the PO's "tap toots, hold repeats").
fn step(toot: &mut Option<Toot>, down: bool, edge: bool, now: f32) -> Moments {
    let mut m = Moments::default();
    match toot {
        None => {
            if edge {
                *toot = Some(Toot { since: now, released: None });
                m.began = true;
            }
        }
        Some(t) => {
            match t.released {
                None if !down => {
                    t.released = Some(now);
                    m.released = true;
                }
                Some(_) if edge => {
                    t.released = None;
                    m.again = true;
                }
                _ => {}
            }
            if t.ends_at().is_some_and(|end| now >= end - HOOK_SLACK) {
                *toot = None;
                m.over = true;
            }
        }
    }
    m
}

/// How many times the wave has come round since the press, for a wave `secs` long: 0 in the first pass, 1 from `secs` on (the second
/// toot of a hold). 0 for a wave of no length.
fn passes(age: f32, secs: f32) -> u32 {
    if secs > 0.0 && age > 0.0 { (age / secs) as u32 } else { 0 }
}

/// The share of its own volume a stopped toot has with `left` s of its fade to go: linear to nothing over `FADE_OUT`.
fn faded(left: f32) -> f32 {
    (left / FADE_OUT).clamp(0.0, 1.0)
}

/// A toot sounding: its timing, its voice (none under BF_MUTE, or if the wave has no samples), the hummer it sounds from (its level object), its
/// own volume now (the entry's x its distance's share, before the class's slider) and how many times the wave has come round (the log's).
struct Sounding {
    toot: Toot,
    voice: Option<Entity>,
    object: u32,
    own: f32,
    passes: u32,
    /// the wave's length (s), for the passes
    secs: f32,
}

/// A toot stopped and fading out: its voice (none under BF_MUTE, where the fade is only logged), its own volume when it stopped and the time left (s).
/// It stays one frame past 0 left, at no volume, before its voice is despawned (`sound`).
struct Fading {
    voice: Option<Entity>,
    own: f32,
    left: f32,
}

/// The horn voice's entity.
#[derive(Component)]
pub(super) struct HornVoice;

/// A BF_TEST_HORN entry: when the button goes down (sim time) and for how long.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tap {
    at: f32,
    hold: f32,
}

/// BF_TEST_HORN's entries: `<s>[,<hold s>]` split by `;`, the hold `TEST_HOLD` if left out. One that doesn't read is skipped with a warning; an
/// empty one (a `;` at the end) quietly.
fn parse(v: &str) -> Vec<Tap> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let mut it = e.split(',').map(str::trim);
        let at = it.next().and_then(|t| t.parse::<f32>().ok()).filter(|t| t.is_finite());
        let hold = match it.next() {
            None | Some("") => Some(TEST_HOLD),
            Some(h) => h.parse::<f32>().ok().filter(|h| h.is_finite() && *h >= 0.0),
        };
        let entry = at.zip(hold).filter(|_| it.next().is_none()).map(|(at, hold)| Tap { at, hold });
        if entry.is_none() {
            warn!("BF_TEST_HORN: {e:?} isn't <s>[,<hold s>]; skipped");
        }
        entry
    }).collect()
}

/// BF_TEST_HORN's entries, read from the environment once (they are the map's sim time, so a later map is not told apart: a run with the hook
/// loads one).
fn taps() -> &'static [Tap] {
    static TAPS: std::sync::OnceLock<Vec<Tap>> = std::sync::OnceLock::new();
    TAPS.get_or_init(|| parse(&std::env::var("BF_TEST_HORN").unwrap_or_default()))
}

/// Whether a hook entry holds the button at sim time `now`, in a frame of `dt` s: from its time for its hold, and for at least the frame
/// that starts it (a hold of 0, or one shorter than a frame, is one frame's press, as `BF_TEST_VB`'s).
fn hook_down(taps: &[Tap], now: f32, dt: f32) -> bool {
    taps.iter().any(|t| now >= t.at - HOOK_SLACK && now < t.at + t.hold.max(dt) - HOOK_SLACK)
}

/// How loud a sound is heard `d` m from the listener by its library entry's distances (the rolloff, `distance_gain`; a 2D entry, min distance
/// -1, at full), as play_vehicle_sound.rs `heard_at` has it.
fn heard_at(d: f32, entry: Option<bf_viewer::bf::audio::SoundParams>) -> f32 {
    entry.map_or(1.0, |e| if e.min_distance >= 0.0 { triggers::sounds::distance_gain(d, e.min_distance, e.max_distance) } else { 1.0 })
}

/// Whether the horn's button is down: (the key H, the left stick's click on any pad). Nothing else sounds it: not Z, the other key for VB 11, not
/// the right stick's click, not a face button.
fn pressed<'a>(keys: &ButtonInput<KeyCode>, pads: impl IntoIterator<Item = &'a Gamepad>) -> (bool, bool) {
    (keys.pressed(HORN_KEY), pads.into_iter().any(|g| g.pressed(HORN_PAD)))
}

/// The horn's system, in the ride's schedule after the view (play_vehicle_camera.rs `place_view`: the listener it is heard from is the view's eye).
pub fn plugin(app: &mut App) {
    app.init_resource::<Horn>()
        .add_systems(vehicles::VehicleUpdate, sound.after(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), leave_map);
}

/// Leaving the map (a level's end, a restart, a quit): the horn's state starts over; its voice goes with the map's entities (play.rs `end_play`).
/// A system of its own on `OnExit(Playing)` and not a call from `end_play` as the other ride modules have, so that no shared signature moves.
fn leave_map(mut horn: ResMut<Horn>) {
    *horn = Horn::default();
}

/// Reads into `game` the horn, which the map's libraries lack (#645): alarm_1 from sdm_e34, m08_b or e16 (`Game::load_sounds_from`: what the map's own
/// libraries have is left alone, so e16 and m08_b read nothing). Called at a map's load, on the load's thread, where the map has a hummer (play.rs
/// `load_map`, after play_vehicle_sound.rs `borrow`), and with the first hummer the map editor puts down on a map that has none (#662,
/// play_placed_vehicles.rs `borrow_sounds`). Returns what it found and where from; BF_SOUND_LOG says so.
pub fn borrow(game: &mut Game) -> Vec<(u32, String)> {
    let found = game.load_sounds_from(&data_dir(), &HORN_DONORS, LANG, &[HORN]);
    if std::env::var("BF_SOUND_LOG").is_ok() {
        for (id, from) in &found {
            println!("sound {id:08x}: the hummer's horn read from {from}'s libraries (the map's own lack it)");
        }
        if !game.sounds.has(HORN) {
            println!("sound {HORN:08x}: the hummer's horn is in no library tried: none plays");
        }
    }
    found
}

/// How the clocks treat a frame (`clock`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Clock {
    /// the game's clock runs: the button is read
    Runs,
    /// nothing runs: the pause menu or the map editor's freeze has the game's clock (each pauses the sinks, this one's too, so the toot and
    /// its fade stand where they are and go on from there after it: `HOLDS_SINKS`), or it is the LOADING cover or a capture's warm-up
    Stands,
    /// another menu has the game's clock (the Squad Command menu, the objectives menu, a tutorial panel, the item list: play.rs `PAUSED`) and
    /// real time runs. No button is read there and the sinks play on, so a toot sounding is stopped and its fade runs on the real step: a hold
    /// would otherwise sound for as long as the menu is up. `BF_CAPTURE_FREEZE`'s hold on the clock (play.rs `PAUSE_FREEZE`, a test tool) counts
    /// as a menu here: a toot sounding as a capture's freeze begins is stopped, "a menu holds the game's clock" in the log
    Held,
}

/// The holders of the game's clock (play.rs `PAUSED`) that pause the sinks as they take it: the pause menu (`PAUSE_MENU`, taken in the frame
/// play_pause_menu.rs `hold` pauses every sink) and the map editor's freeze (`PAUSE_EDITOR`, #192, taken in the frame play_editor_freeze.rs
/// `apply` pauses the world's voices, this one among them), so a frame's bits and the sinks agree.
const HOLDS_SINKS: u32 = PAUSE_MENU | PAUSE_EDITOR;

/// The frame's `Clock`, from the game's step `dt` (`frame_dt`: 0 while any menu holds the clock), the real step `real` (play_pause_menu.rs
/// `real_dt`: 0 only during the LOADING cover or a capture's warm-up) and the frame's own `PAUSED` bits (`paused`: whether a holder that
/// pauses the sinks has the clock, `HOLDS_SINKS`).
fn clock(dt: f32, real: f32, paused: u32) -> Clock {
    if dt > 0.0 {
        Clock::Runs
    } else if paused & HOLDS_SINKS != 0 || real <= 0.0 {
        Clock::Stands
    } else {
        Clock::Held
    }
}

/// The frame's horn (`VehicleUpdate`, after the view): the button read, the toot begun, followed and ended, and the stopped ones faded. Nothing
/// where nothing runs (`Clock::Stands`); where a menu holds the clock (`Clock::Held`) the button is not read, a toot sounding stops, and the
/// button's state stays the last running frame's, so a button held through it makes no toot until it is let go and pressed again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sound(mut commands: Commands, time: Res<Time>, real: Res<Time<Real>>, ctl: Res<VehicleControl>, mut horn: ResMut<Horn>, player: Res<Player>,
                    game: Res<GameData>, mut cache: ResMut<SoundCache>, mut sources: ResMut<Assets<AudioSource>>, settings: Res<Settings>,
                    mode: Res<State<editor::EditorMode>>, menu: Res<super::squad_menu::SquadMenu>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>,
                    mut voices: Query<&mut sound_classes::Voice, With<HornVoice>>, sinks: Query<&AudioSink, With<HornVoice>>) {
    let dt = frame_dt(&time);
    let real = super::pause_menu::real_dt(&real);
    let clock = clock(dt, real, PAUSED.load(std::sync::atomic::Ordering::Relaxed));
    if clock == Clock::Stands {
        return;
    }
    let held = clock == Clock::Held;
    let now = player.sim_time;
    let (log, mute) = (std::env::var("BF_SOUND_LOG").is_ok(), std::env::var("BF_MUTE").is_ok());
    // the button: the hook's, the key's or the pad's L3, and whether this frame is its press (read in a running frame only)
    let (by_hook, by_key, by_pad) = if held { (false, false, false) } else {
        let (by_key, by_pad) = pressed(&keys, pads.iter());
        (hook_down(taps(), now, dt), by_key, by_pad)
    };
    let down = by_hook || by_key || by_pad;
    let horn = &mut *horn;
    let edge = down && !horn.was_down;
    if !held {
        horn.was_down = down;
    }
    let riding = ctl.riding().cloned();
    // (a menu has the clock: see `Clock::Held`; a cutscene has the world, the level's end sets the bit too; the editor's edit mode has no
    // character; a dead player's world is over; the Squad Command menu's cursor has the controls, as `driving::controls`' `blocked`: its open
    // menu has the clock, so it is `Held` first)
    let quiet = if held { Some("a menu holds the game's clock") }
        else if script::in_cutscene() { Some("a cutscene has the world") }
        else if player.dead { Some("the player is dead") }
        else if *mode.get() == editor::EditorMode::Edit { Some("the map editor's edit mode") }
        else if menu.up() { Some("the Squad Command menu is up") }
        // (a flooded hummer's electrics are drowned with its engine: #650, play_vehicle_liquid.rs)
        else if riding.as_ref().is_some_and(|v| super::vehicle_liquid::flooded(v.object as u32)) { Some("the hummer is flooded") }
        // (the horn is the driver's: with the player riding in a passenger's seat after a hand-over, #561, the AI has the wheel, play_vehicle_riders.rs)
        else if riding.is_some() && !super::vehicles::parks(&player) { Some("the player rides in a passenger's seat, not at the wheel") }
        else { None };
    let mix = sound_classes::Mix::from_settings(&settings);
    // (the volume a voice's sink has as the last frame left it, for the log: `sound_classes::revolume` sets it from the voice's own volume in
    // `PostUpdate`; none under BF_MUTE, or before the frame that made the sink)
    let sink_of = |voice: Option<Entity>| voice.and_then(|e| sinks.get(e).ok()).map_or(String::new(), |s| format!(", sink volume {:.2}", s.volume().to_linear()));

    // the toots stopped fade out as the clock runs (the real one where a menu holds the game's)
    let fade_dt = if held { real } else { dt };
    horn.fading.retain_mut(|f| {
        let before = f.left;
        f.left -= fade_dt;
        let own = f.own * faded(f.left);
        if let Some(voice) = f.voice {
            if let Ok(mut v) = voices.get_mut(voice) {
                v.own = own;
            }
            // (the voice outlives the frame that takes it to nothing by one, so that `sound_classes::revolume` applies the 0 to its sink: a
            // despawn in that frame would cut the wave off at the last step's volume, a click, and at a frame longer than the fade at full)
            if before <= 0.0 {
                commands.entity(voice).try_despawn();
            }
        }
        if log && before > 0.0 {
            println!("t={now:6.2} sound {HORN:08x} the hummer's horn fades out: volume {own:.2} ({:.2} of the {:.2} it stopped at{})", faded(f.left), f.own, sink_of(f.voice));
        }
        before > 0.0
    });

    // not at the wheel, or the world is quiet: no toot, and a press now does nothing
    let Some(v) = riding.as_ref().filter(|_| quiet.is_none()) else {
        let why = quiet.filter(|_| riding.is_some()).unwrap_or("the ride is over");
        if edge && by_hook && log {
            println!("t={now:6.2} BF_TEST_HORN: {}: nothing", if riding.is_none() { "the player isn't in a hummer" } else { why });
        }
        stop(horn, now, log, why);
        return;
    };
    let object = v.object as u32;
    if horn.sounding.as_ref().is_some_and(|s| s.object != object) {
        stop(horn, now, log, "another hummer");
    }
    // where it is heard from: the hummer's origin, by the entry's distances from the ride's eye
    let entry = game.0.sounds.params(HORN);
    let origin = v.place().w_axis.truncate();
    let listener = vehicles::listener().unwrap_or(player.position);
    let own = entry.map_or(1.0, |p| p.volume) * heard_at(listener.distance(origin), entry);

    let mut toot = horn.sounding.as_ref().map(|s| s.toot);
    let m = step(&mut toot, down, edge, now);
    if m.began {
        let handle = cache.0.entry(HORN).or_insert_with(|| game.0.sounds.wav(HORN).map(|w| sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }))).clone();
        let class = sound_classes::voice_class(&game.0.sounds, HORN);
        // (its own volume is the entry's from the first frame: a horn has no fade-in, the wave's start is the attack)
        let voice = handle.clone().filter(|_| !mute).map(|h| {
            commands.spawn((AudioPlayer::new(h), PlaybackSettings::LOOP, sound_classes::Voice::new(class, own), HornVoice, Name::new("hummer horn"))).id()
        });
        let secs = game.0.sounds.pcm(HORN).map_or(0.0, |(rate, s)| s.len() as f32 / rate as f32);
        if log {
            let by: Vec<&str> = [(by_hook, "BF_TEST_HORN"), (by_key, "key H"), (by_pad, "pad L3")].into_iter().filter(|b| b.0).map(|b| b.1).collect();
            println!("t={now:6.2} sound {HORN:08x} looping (the hummer's horn, {}): pressed by {}{}{} [{}]", vehicles::name_of(v.name), by.join(" and "),
                     match game.0.borrowed_sounds.iter().find(|b| b.0 == HORN) { Some((_, from)) => format!(", read from {from}'s libraries"), None => String::new() },
                     if mute { ": BF_MUTE" } else if handle.is_none() { ": no sample data" } else { "" }, sound_classes::describe(mix, class, own));
        }
        horn.sounding = Some(Sounding { toot: toot.expect("begun above"), voice, object, own, passes: 0, secs });
    } else if let (Some(s), Some(t)) = (horn.sounding.as_mut(), toot) {
        s.toot = t;
    }
    if m.released && log {
        let t = horn.sounding.as_ref().map(|s| s.toot);
        let held = t.map_or(0.0, |t| now - t.since);
        match t.and_then(|t| t.ends_at()) {
            Some(end) if end > now + HOOK_SLACK => println!("t={now:6.2} sound {HORN:08x} the hummer's horn: the button let go after {held:.2} s: a toot is at least {MIN_TOOT} s, so it plays on until {end:.2}"),
            _ => println!("t={now:6.2} sound {HORN:08x} the hummer's horn: the button let go after {held:.2} s"),
        }
    }
    if m.again && log {
        println!("t={now:6.2} sound {HORN:08x} the hummer's horn: the button pressed again before the toot ended: it goes on as the same toot");
    }
    if m.over {
        stop(horn, now, log, "the toot is over");
        return;
    }
    // the toot sounding: its voice follows the hummer's distance, and the wave's rounds are counted
    if let Some(s) = horn.sounding.as_mut() {
        s.own = own;
        if let Some(Ok(mut vo)) = s.voice.map(|e| voices.get_mut(e)) {
            vo.own = own;
        }
        let round = passes(now - s.toot.since, s.secs);
        if round > s.passes {
            s.passes = round;
            if log {
                println!("t={now:6.2} sound {HORN:08x} the hummer's horn: the wave comes round again (toot {}, {:.3} s a toot{})", round + 1, s.secs, sink_of(s.voice));
            }
        }
    }
}

/// The toot sounding stops (`why` for the log): its voice fades out over `FADE_OUT` where it stands. Nothing if there is none.
fn stop(horn: &mut Horn, now: f32, log: bool, why: &str) {
    let Some(s) = horn.sounding.take() else { return };
    if log {
        println!("t={now:6.2} sound {HORN:08x} stops (the hummer's horn, {why}, {:.2} s after its press; fading out over {FADE_OUT} s)", now - s.toot.since);
    }
    horn.fading.push(Fading { voice: s.voice, own: s.own, left: FADE_OUT });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::hash::h;

    /// The horn's id is the hash of `alarm_1` (the name recovered by hashing, leads.md §1) and its donors are the levels that have the sound.
    #[test]
    fn the_horn_is_alarm_1() {
        assert_eq!(h("alarm_1"), HORN);
        assert_eq!(HORN_DONORS[0], "sdm_e34", "the cheapest read first");
    }

    /// `BF_TEST_HORN`: `<s>[,<hold s>]` split by `;`, the hold 0.1 s if left out; a bad entry is skipped, an empty one too.
    #[test]
    fn the_hook_reads_its_entries() {
        assert_eq!(parse("2.5"), vec![Tap { at: 2.5, hold: TEST_HOLD }]);
        assert_eq!(parse("2.5,1.2"), vec![Tap { at: 2.5, hold: 1.2 }]);
        assert_eq!(parse("2,0.1;4;6, 3.0;"), vec![Tap { at: 2.0, hold: 0.1 }, Tap { at: 4.0, hold: TEST_HOLD }, Tap { at: 6.0, hold: 3.0 }]);
        assert_eq!(parse("2,"), vec![Tap { at: 2.0, hold: TEST_HOLD }]);
        assert_eq!(parse(""), vec![]);
        assert_eq!(parse("x;2,y;3,1,1;nan;4,-1;inf,1"), vec![], "none of them reads");
        assert_eq!(parse("1,0"), vec![Tap { at: 1.0, hold: 0.0 }]);
    }

    /// The hook holds the button from its time for its hold; a hold shorter than a frame is the one frame from its time, and a time the clock
    /// has stepped to within the slack counts (the clock adds 1/15 s a frame in f32).
    #[test]
    fn the_hook_holds_for_its_time_and_at_least_a_frame() {
        let dt = 1.0 / 15.0;
        let t = [Tap { at: 3.0, hold: 0.1 }];
        let frames: Vec<bool> = (0..9).map(|i| hook_down(&t, 2.8 + i as f32 * dt, dt)).collect();
        // (2.80 2.87 2.93 3.00 3.07 3.13 3.20 3.27 3.33: the frames from 3.0 to 3.1)
        assert_eq!(frames, [false, false, false, true, true, false, false, false, false]);
        let tap = [Tap { at: 3.0, hold: 0.0 }];
        let frames: Vec<bool> = (0..6).map(|i| hook_down(&tap, 2.87 + i as f32 * dt, dt)).collect();
        assert_eq!(frames, [false, false, true, false, false, false], "a hold of 0 is the one frame");
        assert!(hook_down(&t, 3.0 - 0.0005, dt), "within the slack of its time");
        assert!(!hook_down(&t, 2.99, dt));
        assert!(!hook_down(&[], 3.0, dt));
        // (one entry after another)
        let two = [Tap { at: 3.0, hold: 0.1 }, Tap { at: 5.0, hold: 1.0 }];
        assert!(hook_down(&two, 5.5, dt) && !hook_down(&two, 4.0, dt) && !hook_down(&two, 6.01, dt));
    }

    /// The button is H or the left stick's click on any pad, and nothing else: not Z (the other key for VB 11), the right stick's click, a face
    /// or shoulder button, a trigger, the d-pad, nor another key.
    #[test]
    fn the_button_is_h_and_l3_and_nothing_else() {
        let pad = |buttons: &[GamepadButton]| {
            let mut g = Gamepad::default();
            for b in buttons {
                g.digital_mut().press(*b);
            }
            g
        };
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(pressed(&keys, []), (false, false));
        keys.press(KeyCode::KeyH);
        assert_eq!(pressed(&keys, []), (true, false));
        keys.release(KeyCode::KeyH);
        let others: Vec<Gamepad> = [GamepadButton::South, GamepadButton::East, GamepadButton::West, GamepadButton::North, GamepadButton::LeftTrigger,
                                    GamepadButton::RightTrigger, GamepadButton::LeftTrigger2, GamepadButton::RightTrigger2, GamepadButton::RightThumb,
                                    GamepadButton::Start, GamepadButton::Select, GamepadButton::DPadUp].map(|b| pad(&[b])).into();
        assert_eq!(pressed(&keys, &others), (false, false));
        for k in [KeyCode::KeyZ, KeyCode::KeyG, KeyCode::Space, KeyCode::KeyW, KeyCode::Tab, KeyCode::KeyE] {
            keys.press(k);
        }
        assert_eq!(pressed(&keys, &others), (false, false), "no other key or button sounds it");
        let l3 = pad(&[GamepadButton::LeftThumb]);
        assert_eq!(pressed(&keys, [&others[0], &l3]), (false, true), "L3 on any pad");
        keys.press(KeyCode::KeyH);
        assert_eq!(pressed(&keys, [&l3]), (true, true));
    }

    /// A tap shorter than `MIN_TOOT` plays `MIN_TOOT`: began at the press, released a frame later, over `MIN_TOOT` after the press and no sooner.
    #[test]
    fn a_tap_plays_the_shortest_toot() {
        let dt = 1.0 / 15.0;
        let mut toot = None;
        let m = step(&mut toot, true, true, 1.0);
        assert_eq!(m, Moments { began: true, ..default() });
        assert_eq!(toot, Some(Toot { since: 1.0, released: None }));
        // (still down: nothing changes)
        assert_eq!(step(&mut toot, true, false, 1.0 + dt), Moments::default());
        // (let go after 2 frames, 0.13 s)
        let m = step(&mut toot, false, false, 1.0 + 2.0 * dt);
        assert_eq!(m, Moments { released: true, ..default() });
        assert_eq!(toot.unwrap().ends_at(), Some(1.0 + MIN_TOOT));
        // (it goes on until MIN_TOOT after the press: 4 frames = 0.267 s are not enough, 5 = 0.333 s are)
        for k in 3..5 {
            assert_eq!(step(&mut toot, false, false, 1.0 + k as f32 * dt), Moments::default(), "frame {k}");
        }
        let m = step(&mut toot, false, false, 1.0 + 5.0 * dt);
        assert_eq!(m, Moments { over: true, ..default() });
        assert_eq!(toot, None);
        // (a frame of the slack: the clock steps as 1.0 + 0.3 = 1.2999 in f32)
        let mut toot = Some(Toot { since: 1.0, released: Some(1.0) });
        assert!(step(&mut toot, false, false, 1.0 + MIN_TOOT - 0.0005).over);
    }

    /// A hold that has run past `MIN_TOOT` ends at its release: released and over in the one frame; and the hold goes on while it is down, as
    /// long as that is.
    #[test]
    fn a_hold_plays_as_long_as_the_button_is_down() {
        let mut toot = None;
        step(&mut toot, true, true, 0.0);
        for k in 1..60 {
            assert_eq!(step(&mut toot, true, false, k as f32 / 15.0), Moments::default(), "frame {k}");
        }
        let m = step(&mut toot, false, false, 4.0);
        assert_eq!(m, Moments { released: true, over: true, ..default() });
        assert_eq!(toot, None);
        // (a hold of exactly the minimum: released at 0.3 s is over at once, and one let go at 0.29 s is over at 0.3)
        let mut toot = Some(Toot { since: 5.0, released: None });
        assert_eq!(step(&mut toot, false, false, 5.0 + MIN_TOOT), Moments { released: true, over: true, ..default() });
    }

    /// A press again before the toot has ended takes the release back: the toot goes on as the one (one voice), and ends at the next release.
    #[test]
    fn a_press_again_within_the_toot_goes_on_as_the_same_toot() {
        let dt = 1.0 / 15.0;
        let mut toot = None;
        step(&mut toot, true, true, 1.0);
        assert!(step(&mut toot, false, false, 1.0 + dt).released);
        let m = step(&mut toot, true, true, 1.0 + 2.0 * dt);
        assert_eq!(m, Moments { again: true, ..default() });
        assert_eq!(toot, Some(Toot { since: 1.0, released: None }), "the same toot: the same start");
        // (down past the minimum, then let go: it ends there)
        assert_eq!(step(&mut toot, true, false, 2.0), Moments::default());
        assert_eq!(step(&mut toot, false, false, 2.1), Moments { released: true, over: true, ..default() });
        // (a press after it has ended is a new toot)
        let m = step(&mut toot, true, true, 2.2);
        assert_eq!(m, Moments { began: true, ..default() });
        assert_eq!(toot.unwrap().since, 2.2);
    }

    /// A button held since before the ride (down with no press) begins nothing; one let go while no toot sounds does nothing.
    #[test]
    fn a_button_held_from_before_makes_no_toot() {
        let mut toot = None;
        for k in 0..10 {
            assert_eq!(step(&mut toot, true, false, k as f32), Moments::default());
        }
        assert_eq!(toot, None);
        assert_eq!(step(&mut toot, false, false, 11.0), Moments::default());
    }

    /// The wave's rounds: none in its first pass, one from its length on (the second toot of a hold), a second from twice that; none for a wave
    /// with no length or an age before the press.
    #[test]
    fn a_hold_counts_the_waves_rounds() {
        let secs = 23424.0 / 22050.0;
        assert_eq!(passes(0.0, secs), 0);
        assert_eq!(passes(1.0, secs), 0);
        assert_eq!(passes(secs + 0.001, secs), 1);
        assert_eq!(passes(2.0, secs), 1);
        assert_eq!(passes(2.0 * secs + 0.001, secs), 2);
        assert_eq!(passes(5.0, 0.0), 0);
        assert_eq!(passes(-1.0, secs), 0);
    }

    /// The fade is linear to nothing over `FADE_OUT`: all of the volume with the whole fade to go, half with half, none at the end and after it.
    #[test]
    fn the_fade_is_linear_over_its_time() {
        assert_eq!(faded(FADE_OUT), 1.0);
        assert!((faded(FADE_OUT / 2.0) - 0.5).abs() < 1e-6);
        assert_eq!(faded(0.0), 0.0);
        assert_eq!(faded(-1.0), 0.0);
        assert_eq!(faded(10.0), 1.0);
    }

    /// The clocks of a frame: the game's step running reads the button; none with the pause menu or the map editor's freeze holding it (the
    /// sinks paused too, with another menu or not) or none of the real step either (the LOADING cover, a capture's warm-up) stands; none with
    /// another menu holding it and the real step running is held.
    #[test]
    fn the_clocks_decide_what_a_frame_does() {
        let dt = 1.0 / 15.0;
        assert_eq!(clock(dt, dt, 0), Clock::Runs);
        assert_eq!(clock(0.0, dt, PAUSE_MENU), Clock::Stands, "the pause menu pauses the sinks: the toot stands");
        assert_eq!(clock(0.0, dt, PAUSE_EDITOR), Clock::Stands, "the map editor's freeze pauses the world's voices: the toot stands (#192)");
        assert_eq!(clock(0.0, dt, PAUSE_EDITOR | PAUSE_ITEMS), Clock::Stands);
        assert_eq!(clock(0.0, 0.0, PAUSE_LOADING), Clock::Stands, "the loading cover: nothing is sounding");
        assert_eq!(clock(0.0, 0.0, 0), Clock::Stands, "a capture's warm-up: nothing is sounding");
        assert_eq!(clock(0.0, 0.0, PAUSE_MENU), Clock::Stands);
        assert_eq!(clock(0.0, dt, PAUSE_SQUAD), Clock::Held, "the Squad Command menu: the sinks play on");
        assert_eq!(clock(0.0, dt, PAUSE_OBJECTIVES | PAUSE_PANELS | PAUSE_ITEMS), Clock::Held, "the objectives menu, a panel, the item list");
        assert_eq!(clock(0.0, dt, PAUSE_FREEZE), Clock::Held, "BF_CAPTURE_FREEZE's hold counts as a menu: the toot stops");
    }

    /// The horn is heard at full inside the entry's 15 m (the ride's eye is 9.6 m from the hummer) and fades by the rolloff past it, to nothing at
    /// the entry's 60 m; a 2D entry is at full.
    #[test]
    fn the_horn_is_heard_at_full_from_the_rides_eye() {
        let entry = Some(bf_viewer::bf::audio::SoundParams { min_distance: 15.0, max_distance: 60.0, volume: 1.0 });
        assert_eq!(heard_at(9.6, entry), 1.0);
        assert_eq!(heard_at(15.0, entry), 1.0);
        assert!(heard_at(30.0, entry) < 1.0 && heard_at(30.0, entry) > 0.0);
        assert_eq!(heard_at(60.0, entry), 0.0);
        assert_eq!(heard_at(100.0, entry), 0.0);
        let flat = Some(bf_viewer::bf::audio::SoundParams { min_distance: -1.0, max_distance: 10.0, volume: 1.0 });
        assert_eq!(heard_at(500.0, flat), 1.0);
        assert_eq!(heard_at(500.0, None), 1.0);
    }

    /// The real archives (skipped where the data is not): alarm_1 is sdm_e34's, e16's and m08_b's, a 1.062 s mono 22050 Hz wave with the
    /// entry 15 / 60 / 1 of the sfx class; the other six hummer maps (m08_a, mp8, m03_c, e10, sdm_e10, sdm_m03) don't have it, so they read it from
    /// sdm_e34, the first donor; and a game that has e16's libraries leaves its own alone and reads nothing.
    #[test]
    fn the_horn_comes_from_sdm_e34_where_a_map_lacks_it() {
        use bf_viewer::bf::{archive::Archive, bxml::SchemaSet};
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from("../Brute Force/data"));
        let Ok(common) = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")) else {
            eprintln!("no game data at {}: the archive test is skipped", dir.display());
            return;
        };
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).expect("a schema")).expect("a schema that reads");
        }
        let ask = |level: &str| Game::sound_bank_from(&schemas, &dir, level, LANG, &[HORN].into_iter().collect()).unwrap();
        let sdm_e34 = ask("sdm_e34");
        assert!(sdm_e34.has(HORN));
        let p = sdm_e34.params(HORN).expect("the entry");
        assert_eq!((p.min_distance, p.max_distance, p.volume), (15.0, 60.0, 1.0));
        assert_eq!(sound_classes::voice_class(&sdm_e34, HORN), sound_classes::SoundClass::Sfx);
        let (rate, pcm) = sdm_e34.pcm(HORN).expect("a mono ADPCM wave");
        assert_eq!((rate, pcm.len()), (22050, 23424));
        for level in ["e16", "m08_b"] {
            assert!(ask(level).has(HORN), "{level} has it");
        }
        for level in ["m08_a", "mp8", "m03_c", "e10", "sdm_e10", "sdm_m03"] {
            assert!(!ask(level).has(HORN), "{level} lacks it");
        }
        // (a game with e16's libraries, as `load_map` has them: its own wave is left alone, nothing is borrowed)
        let mut game = Game::empty(schemas);
        game.load_extra_sounds(&dir, "e16").unwrap();
        game.load_level_streams(&dir, "e16", LANG).unwrap();
        assert!(game.sounds.has(HORN));
        assert!(game.load_sounds_from(&dir, &HORN_DONORS, LANG, &[HORN]).is_empty());
        // (and one without it takes it from sdm_e34)
        let mut game = Game::empty(game.schemas.clone());
        game.load_extra_sounds(&dir, "m08_a").unwrap();
        game.load_level_streams(&dir, "m08_a", LANG).unwrap();
        assert!(!game.sounds.has(HORN));
        assert_eq!(game.load_sounds_from(&dir, &HORN_DONORS, LANG, &[HORN]), vec![(HORN, "sdm_e34".to_string())]);
        assert!(game.sounds.has(HORN));
    }
}
